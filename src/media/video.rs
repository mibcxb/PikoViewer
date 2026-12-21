//! FFmpeg executable discovery, video thumbnails and playback worker.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender, bounded};
use egui::{ColorImage, TextureHandle};

use crate::media::audio::AudioEngine;
use crate::media::kill_child;

pub(crate) fn ffmpeg_bin(name: &str) -> PathBuf {
    let exe = if cfg!(windows) {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = std::env::var("FFMPEG_DIR") {
        candidates.push(PathBuf::from(&dir).join("bin").join(&exe));
    }
    #[cfg(windows)]
    candidates
        .push(PathBuf::from(r"C:\ffmpeg\ffmpeg-master-latest-win64-gpl-shared\bin").join(&exe));
    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from("/opt/homebrew/bin").join(&exe));
        candidates.push(PathBuf::from("/usr/local/bin").join(&exe));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        candidates.push(PathBuf::from("/usr/bin").join(&exe));
        candidates.push(PathBuf::from("/usr/local/bin").join(&exe));
        candidates.push(PathBuf::from("/snap/bin").join(&exe));
    }
    for c in candidates {
        if c.exists() {
            return c;
        }
    }
    PathBuf::from(exe)
}

pub(crate) fn ffmpeg_exe() -> PathBuf {
    ffmpeg_bin("ffmpeg")
}

pub(crate) fn ffprobe_exe() -> PathBuf {
    ffmpeg_bin("ffprobe")
}

static FFMPEG_AVAILABLE: OnceLock<bool> = OnceLock::new();

pub(crate) fn ffmpeg_available() -> bool {
    *FFMPEG_AVAILABLE.get_or_init(|| {
        Command::new(ffmpeg_exe())
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    })
}

pub(crate) fn format_ts(ms: f64) -> String {
    let s = (ms / 1000.0).max(0.0);
    let secs = s as u64;
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let sec = secs % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, sec)
    } else {
        format!("{:02}:{:02}", m, sec)
    }
}

pub(crate) fn decode_video_thumb(path: &Path) -> Option<ColorImage> {
    if !ffmpeg_available() {
        return None;
    }
    let local = if crate::remote::is_remote_path(path) {
        crate::remote::materialize(path)?
    } else {
        path.to_path_buf()
    };
    let out = Command::new(ffmpeg_exe())
        .args([
            "-loglevel",
            "error",
            "-y",
            "-ss",
            "0.5",
            "-i",
            local.to_string_lossy().as_ref(),
            "-vf",
            "scale='min(224,iw)':-2",
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.is_empty() {
        return None;
    }
    let img = image::load_from_memory(&out.stdout).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}

/// Parse ffprobe's JSON output at the boundary into (width, height, duration_ms, fps).
fn parse_probe_json(s: &str) -> Option<(u32, u32, f64, f64)> {
    let v: serde_json::Value = serde_json::from_str(s).ok()?;
    let stream = v.get("streams")?.as_array()?.first()?;
    let w = u32::try_from(stream.get("width")?.as_u64()?).ok()?;
    let h = u32::try_from(stream.get("height")?.as_u64()?).ok()?;
    let fps_text = stream
        .get("r_frame_rate")
        .and_then(|x| x.as_str())
        .unwrap_or("30/1");
    let fps = if let Some((a, b)) = fps_text.split_once('/') {
        match (a.parse::<f64>(), b.parse::<f64>()) {
            (Ok(a), Ok(b)) if b > 0.0 => a / b,
            _ => 30.0,
        }
    } else {
        fps_text.parse::<f64>().unwrap_or(30.0)
    };
    let fps = if fps.is_finite() && fps > 0.0 {
        fps.max(1.0)
    } else {
        30.0
    };
    let duration = v
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| {
            d.as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .or_else(|| d.as_f64())
        })
        .unwrap_or(0.0);
    let duration = if duration.is_finite() {
        duration.max(0.0)
    } else {
        0.0
    };
    if w == 0 || h == 0 {
        return None;
    }
    Some((w, h, duration, fps))
}

fn probe_video(path: &Path) -> Option<(u32, u32, f64, f64)> {
    if !ffmpeg_available() {
        return None;
    }
    let out = Command::new(ffprobe_exe())
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,r_frame_rate",
            "-show_entries",
            "format=duration",
            "-of",
            "json",
            path.to_string_lossy().as_ref(),
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_probe_json(&String::from_utf8_lossy(&out.stdout))
}

/// Maximum queued chunks between the FFmpeg reader thread and the video worker.
/// Bounded channels provide backpressure so a paused or slow consumer cannot
/// buffer an entire decoded video in memory.
const FRAME_CHANNEL_CHUNKS: usize = 8;

fn pull_frame_chunks(rx: &XReceiver<Vec<u8>>, bytes: &mut Vec<u8>, frame_len: usize) {
    while bytes.len() < frame_len {
        match rx.try_recv() {
            Ok(chunk) => bytes.extend_from_slice(&chunk),
            Err(_) => break,
        }
    }
}

fn spawn_ffmpeg(path: &Path, seek_sec: f64, w: u32, h: u32) -> Option<(Child, XReceiver<Vec<u8>>)> {
    let mut cmd = Command::new(ffmpeg_exe());
    cmd.args(["-loglevel", "error", "-y"]);
    if seek_sec > 0.0 {
        cmd.args(["-ss", &format!("{}", seek_sec)]);
    }
    cmd.arg("-i")
        .arg(path)
        .args([
            "-an",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-vf",
            &format!("scale={}:{}", w, h),
            "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let (tx, rx) = bounded(FRAME_CHANNEL_CHUNKS);
    thread::Builder::new()
        .name("video-reader".into())
        .spawn(move || {
            let mut buf = [0u8; 65536];
            loop {
                match stdout.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        })
        .ok();
    Some((child, rx))
}

pub(crate) enum VideoCmd {
    Open { path: PathBuf, seq: u64 },
    Play,
    Pause,
    Seek(f64),
    Close,
    SetVolume(f32),
    SetMuted(bool),
}

pub(crate) enum VideoEvent {
    Opened {
        seq: u64,
        w: u32,
        h: u32,
        duration_ms: f64,
        fps: f64,
    },
    Frame {
        seq: u64,
        img: ColorImage,
        pos_ms: f64,
    },
    End {
        seq: u64,
    },
    Error {
        seq: u64,
        msg: String,
    },
}

pub(crate) struct VideoUiState {
    pub(crate) path: PathBuf,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) duration_ms: f64,
    pub(crate) fps: f64,
    pub(crate) playing: bool,
    pub(crate) pos_ms: f64,
    pub(crate) volume: f32,
    pub(crate) muted: bool,
    pub(crate) tex: Option<TextureHandle>,
    pub(crate) failed: Option<String>,
}

pub(crate) fn video_worker(cmd_rx: XReceiver<VideoCmd>, ev_tx: XSender<VideoEvent>) {
    let mut child: Option<Child> = None;
    let mut frames_rx: Option<XReceiver<Vec<u8>>> = None;
    let mut current_path: Option<PathBuf> = None;
    let mut bytes: Vec<u8> = Vec::new();
    let mut w: u32 = 0;
    let mut h: u32 = 0;
    let mut fps: f64 = 30.0;
    let mut duration_ms: f64;
    let mut pos_ms: f64 = 0.0;
    let mut frame_idx: u64 = 0;
    let mut playing = false;
    let mut current_seq: u64 = 0;
    let mut audio: Option<AudioEngine> = None;
    let mut play_anchor = std::time::Instant::now();
    let mut play_anchor_pos_ms = 0.0f64;

    #[allow(clippy::too_many_arguments)]
    fn read_one_frame(
        bytes: &mut Vec<u8>,
        frames_rx: &XReceiver<Vec<u8>>,
        frame_len: usize,
        ev_tx: &XSender<VideoEvent>,
        w: u32,
        h: u32,
        fps: f64,
        frame_idx: u64,
        seq: u64,
    ) {
        while bytes.len() < frame_len {
            match frames_rx.recv_timeout(Duration::from_millis(100)) {
                Ok(chunk) => bytes.extend_from_slice(&chunk),
                Err(_) => break,
            }
        }
        if bytes.len() >= frame_len {
            let rgba: Vec<u8> = bytes.drain(..frame_len).collect();
            let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            let pos = frame_idx as f64 * 1000.0 / fps;
            let _ = ev_tx.send(VideoEvent::Frame {
                seq,
                img: ci,
                pos_ms: pos,
            });
        }
    }

    loop {
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                VideoCmd::Open { path, seq } => {
                    kill_child(&mut child);
                    frames_rx = None;
                    bytes.clear();
                    audio = None;
                    playing = false;
                    current_seq = seq;
                    crate::dbg_fmt(format_args!("video worker open {:?}", path));
                    if !ffmpeg_available() {
                        let _ = ev_tx.send(VideoEvent::Error {
                            seq,
                            msg: "FFmpeg not found".into(),
                        });
                        continue;
                    }
                    let local_path = if crate::remote::is_remote_path(&path) {
                        match crate::remote::materialize(&path) {
                            Some(p) => p,
                            None => {
                                let _ = ev_tx.send(VideoEvent::Error {
                                    seq,
                                    msg: crate::i18n::t("无法下载远程视频"),
                                });
                                continue;
                            }
                        }
                    } else {
                        path
                    };
                    current_path = Some(local_path.clone());
                    match probe_video(&local_path) {
                        Some((pw, ph, pdur, pfps)) => {
                            let maxdim = 1280u32;
                            let scale = if pw.max(ph) > maxdim {
                                maxdim as f64 / pw.max(ph) as f64
                            } else {
                                1.0
                            };
                            w = ((pw as f64 * scale).round() as u32).max(2);
                            h = ((ph as f64 * scale).round() as u32).max(2);
                            fps = pfps;
                            duration_ms = pdur * 1000.0;
                            frame_idx = 0;
                            playing = false;
                            pos_ms = 0.0;
                            if let Some((c, rx)) = spawn_ffmpeg(&local_path, 0.0, w, h) {
                                child = Some(c);
                                frames_rx = Some(rx);
                            }
                            if ffmpeg_available() {
                                let mut engine = AudioEngine::new();
                                engine.open(&local_path);
                                audio = Some(engine);
                            }
                            let _ = ev_tx.send(VideoEvent::Opened {
                                seq: current_seq,
                                w,
                                h,
                                duration_ms,
                                fps,
                            });
                            if let Some(rx) = &frames_rx {
                                read_one_frame(
                                    &mut bytes,
                                    rx,
                                    (w * h * 4) as usize,
                                    &ev_tx,
                                    w,
                                    h,
                                    fps,
                                    frame_idx,
                                    current_seq,
                                );
                                frame_idx += 1;
                            }
                        }
                        None => {
                            audio = None;
                            let _ = ev_tx.send(VideoEvent::Error {
                                seq: current_seq,
                                msg: "probe failed".into(),
                            });
                        }
                    }
                }
                VideoCmd::Play => {
                    playing = true;
                    play_anchor = std::time::Instant::now();
                    play_anchor_pos_ms = if pos_ms.is_finite() {
                        pos_ms.max(0.0)
                    } else {
                        0.0
                    };
                    if let Some(a) = &mut audio {
                        a.play(play_anchor_pos_ms);
                    }
                }
                VideoCmd::Pause => {
                    playing = false;
                    pos_ms = play_anchor_pos_ms + play_anchor.elapsed().as_secs_f64() * 1000.0;
                    if let Some(a) = &mut audio {
                        a.pause();
                    }
                }
                VideoCmd::Seek(ms) => {
                    let ms = ms.max(0.0);
                    pos_ms = ms;
                    play_anchor = std::time::Instant::now();
                    play_anchor_pos_ms = ms;
                    if let Some(a) = &mut audio {
                        a.seek(ms, playing);
                    }
                    if child.is_some() {
                        kill_child(&mut child);
                        frames_rx = None;
                        bytes.clear();
                        frame_idx = ((pos_ms / 1000.0) * fps) as u64;
                        if let Some(cp) = &current_path
                            && let Some((c, rx)) = spawn_ffmpeg(cp, pos_ms / 1000.0, w, h)
                        {
                            child = Some(c);
                            frames_rx = Some(rx);
                        }
                        if let Some(rx) = &frames_rx {
                            read_one_frame(
                                &mut bytes,
                                rx,
                                (w * h * 4) as usize,
                                &ev_tx,
                                w,
                                h,
                                fps,
                                frame_idx,
                                current_seq,
                            );
                            frame_idx += 1;
                        }
                    }
                }
                VideoCmd::Close => {
                    kill_child(&mut child);
                    frames_rx = None;
                    bytes.clear();
                    playing = false;
                    audio = None;
                }
                VideoCmd::SetVolume(v) => {
                    if let Some(a) = &audio {
                        a.set_volume(v);
                    }
                }
                VideoCmd::SetMuted(m) => {
                    if let Some(a) = &audio {
                        a.set_muted(m);
                    }
                }
            }
        }

        if playing {
            let frame_len = (w * h * 4) as usize;
            if let Some(rx) = &frames_rx {
                pull_frame_chunks(rx, &mut bytes, frame_len);
            }
            if bytes.len() >= frame_len {
                let target_ms = frame_idx as f64 * 1000.0 / fps;
                let wall_now_ms = play_anchor_pos_ms + play_anchor.elapsed().as_secs_f64() * 1000.0;
                let now_ms = audio
                    .as_ref()
                    .and_then(|a| a.position_ms())
                    .unwrap_or(wall_now_ms);
                if target_ms > now_ms + 1.5 {
                    let wait = (target_ms - now_ms).clamp(1.0, 10.0) as u64;
                    thread::sleep(Duration::from_millis(wait));
                    continue;
                }
                let rgba: Vec<u8> = bytes.drain(..frame_len).collect();
                let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                pos_ms = target_ms;
                frame_idx += 1;
                let _ = ev_tx.send(VideoEvent::Frame {
                    seq: current_seq,
                    img: ci,
                    pos_ms,
                });
            } else if child
                .as_mut()
                .and_then(|c| c.try_wait().ok())
                .flatten()
                .is_some()
            {
                playing = false;
                let _ = ev_tx.send(VideoEvent::End { seq: current_seq });
            } else {
                thread::sleep(Duration::from_millis(2));
            }
        } else {
            thread::sleep(Duration::from_millis(15));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{format_ts, parse_probe_json, pull_frame_chunks};

    #[test]
    fn format_ts_pads_minutes_and_shows_hours() {
        assert_eq!(format_ts(0.0), "00:00");
        assert_eq!(format_ts(65_000.0), "01:05");
        assert_eq!(format_ts(3_665_000.0), "1:01:05");
    }

    #[test]
    fn frame_buffer_stops_after_one_frame() {
        let (tx, rx) = crossbeam_channel::unbounded();
        for _ in 0..10 {
            tx.send(vec![1u8; 64]).unwrap();
        }
        let mut bytes = Vec::new();
        pull_frame_chunks(&rx, &mut bytes, 128);
        assert_eq!(bytes.len(), 128);
        assert!(rx.try_recv().is_ok(), "extra chunks must stay queued");
    }

    #[test]
    fn parse_probe_json_uses_structural_json_parsing() {
        let json = r#"{"streams":[{"width":640,"height":360,"r_frame_rate":"30000/1001"}],"format":{"duration":"12.5"}}"#;
        let (w, h, dur, fps) = parse_probe_json(json).unwrap();
        assert_eq!((w, h), (640, 360));
        assert!((dur - 12.5).abs() < 1e-9);
        assert!((fps - 30000.0 / 1001.0).abs() < 1e-9);

        let reordered = r#"{"format":{"duration":"3"},"streams":[{"codec_name":"h264","height":1080,"r_frame_rate":"25/1","width":1920}]}"#;
        assert_eq!(parse_probe_json(reordered), Some((1920, 1080, 3.0, 25.0)));
        assert!(parse_probe_json("not json").is_none());
        assert!(parse_probe_json(r#"{"streams":[],"format":{"duration":"1"}}"#).is_none());
    }
}
