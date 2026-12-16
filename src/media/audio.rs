//! Video audio output: FFmpeg decodes PCM and cpal plays it on the default device.

use std::collections::VecDeque;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};

use crate::media::kill_child;
use crate::media::video::{ffmpeg_available, ffmpeg_exe};

struct AudioShared {
    buffer: Mutex<VecDeque<f32>>,
    paused: AtomicBool,
    muted: AtomicBool,
    volume_bits: AtomicU32,
    played_samples: AtomicU64,
    source_ended: AtomicBool,
}

impl AudioShared {
    fn new() -> Self {
        Self {
            buffer: Mutex::new(VecDeque::new()),
            paused: AtomicBool::new(true),
            muted: AtomicBool::new(false),
            volume_bits: AtomicU32::new(1.0f32.to_bits()),
            played_samples: AtomicU64::new(0),
            source_ended: AtomicBool::new(true),
        }
    }

    fn volume(&self) -> f32 {
        f32::from_bits(self.volume_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0)
    }

    fn clear(&self) {
        self.buffer
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }
}

fn fill_output<T: SizedSample + FromSample<f32>>(data: &mut [T], shared: &AudioShared) {
    let paused = shared.paused.load(Ordering::Relaxed);
    if paused {
        for sample in data.iter_mut() {
            *sample = T::from_sample(0.0f32);
        }
        return;
    }
    let gain = if shared.muted.load(Ordering::Relaxed) {
        0.0
    } else {
        shared.volume()
    };
    // Never block the real-time callback on the producer's lock; a rare failed
    // try_lock produces one silent buffer instead of a glitch/stall.
    let Ok(mut buf) = shared.buffer.try_lock() else {
        for sample in data.iter_mut() {
            *sample = T::from_sample(0.0f32);
        }
        return;
    };
    let mut consumed = 0u64;
    for sample in data.iter_mut() {
        let v = if let Some(s) = buf.pop_front() {
            consumed += 1;
            s * gain
        } else {
            0.0
        };
        *sample = T::from_sample(v);
    }
    if consumed > 0 {
        shared.played_samples.fetch_add(consumed, Ordering::Relaxed);
    }
}

fn samples_to_ms(start_ms: f64, samples: u64, sample_rate: u32, channels: u16) -> Option<f64> {
    if samples == 0 || sample_rate == 0 || channels == 0 {
        return None;
    }
    let per_second = sample_rate as f64 * channels as f64;
    Some(start_ms + samples as f64 * 1000.0 / per_second)
}

fn build_stream(
    device: &cpal::Device,
    config: &StreamConfig,
    format: SampleFormat,
    shared: Arc<AudioShared>,
) -> Option<cpal::Stream> {
    macro_rules! try_build {
        ($ty:ty) => {{
            let shared = shared.clone();
            device
                .build_output_stream(
                    config,
                    move |data: &mut [$ty], _: &cpal::OutputCallbackInfo| {
                        fill_output(data, &shared)
                    },
                    |e| crate::dbg_fmt(format_args!("audio stream error: {e}")),
                    None,
                )
                .ok()
        }};
    }
    match format {
        SampleFormat::F32 => try_build!(f32),
        SampleFormat::F64 => try_build!(f64),
        SampleFormat::I16 => try_build!(i16),
        SampleFormat::I32 => try_build!(i32),
        SampleFormat::I64 => try_build!(i64),
        SampleFormat::I8 => try_build!(i8),
        SampleFormat::U16 => try_build!(u16),
        SampleFormat::U32 => try_build!(u32),
        SampleFormat::U64 => try_build!(u64),
        SampleFormat::U8 => try_build!(u8),
        _ => None,
    }
}

fn init_stream(shared: &Arc<AudioShared>) -> Option<(cpal::Stream, u32, u16)> {
    let host = cpal::default_host();
    let device = match host.default_output_device() {
        Some(d) => d,
        None => match host.output_devices() {
            Ok(mut devices) => match devices.next() {
                Some(d) => d,
                None => {
                    crate::dbg_fmt(format_args!("audio init: no output device found"));
                    return None;
                }
            },
            Err(e) => {
                crate::dbg_fmt(format_args!("audio init: enumerate devices error: {e}"));
                return None;
            }
        },
    };
    let supported = match device.default_output_config() {
        Ok(c) => c,
        Err(e) => {
            crate::dbg_fmt(format_args!("audio init: default_output_config error: {e}"));
            return None;
        }
    };
    let sample_rate = supported.sample_rate().0.max(8000);
    let channels = supported.channels().max(1);
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let Some(stream) = build_stream(&device, &config, format, shared.clone()) else {
        crate::dbg_fmt(format_args!(
            "audio init: build_output_stream failed format={format:?} rate={sample_rate} channels={channels}"
        ));
        return None;
    };
    Some((stream, sample_rate, channels))
}

/// Convert raw little-endian i16 PCM bytes to normalized f32 samples. A trailing
/// odd byte is kept in `carry` for the next chunk.
pub(crate) fn decode_s16le(raw: &[u8], carry: &mut Option<u8>, out: &mut Vec<f32>) {
    let mut idx = 0usize;
    if let Some(b0) = carry.take()
        && !raw.is_empty()
    {
        out.push(i16::from_le_bytes([b0, raw[0]]) as f32 / 32768.0);
        idx = 1;
    }
    while idx + 1 < raw.len() {
        out.push(i16::from_le_bytes([raw[idx], raw[idx + 1]]) as f32 / 32768.0);
        idx += 2;
    }
    if idx < raw.len() {
        *carry = Some(raw[idx]);
    }
}

pub(crate) struct AudioEngine {
    shared: Arc<AudioShared>,
    stream: Option<cpal::Stream>,
    child: Option<Child>,
    stop_reader: Option<Arc<AtomicBool>>,
    path: Option<PathBuf>,
    sample_rate: u32,
    channels: u16,
    started: bool,
    start_ms: f64,
}

impl AudioEngine {
    pub(crate) fn new() -> Self {
        let shared = Arc::new(AudioShared::new());
        let (stream, sample_rate, channels) = match init_stream(&shared) {
            Some((s, rate, ch)) => {
                if s.play().is_ok() {
                    (Some(s), rate, ch)
                } else {
                    (None, 48_000, 2)
                }
            }
            None => (None, 48_000, 2),
        };
        crate::dbg_fmt(format_args!(
            "audio init: available={} rate={} channels={}",
            stream.is_some(),
            sample_rate,
            channels
        ));
        Self {
            shared,
            stream,
            child: None,
            stop_reader: None,
            path: None,
            sample_rate,
            channels,
            started: false,
            start_ms: 0.0,
        }
    }

    fn stop_process(&mut self) {
        if let Some(stop) = self.stop_reader.take() {
            stop.store(true, Ordering::Relaxed);
        }
        kill_child(&mut self.child);
        self.started = false;
    }

    fn start_process(&mut self, start_ms: f64) {
        self.stop_process();
        self.shared.clear();
        self.shared.played_samples.store(0, Ordering::Relaxed);
        self.shared.source_ended.store(false, Ordering::Relaxed);
        self.start_ms = start_ms.max(0.0);
        if self.stream.is_none() || !ffmpeg_available() {
            return;
        }
        let Some(path) = self.path.clone() else {
            return;
        };
        let mut cmd = Command::new(ffmpeg_exe());
        cmd.args(["-loglevel", "error", "-y"]);
        if start_ms > 1.0 {
            cmd.args(["-ss", &format!("{:.3}", start_ms / 1000.0)]);
        }
        cmd.arg("-i").arg(&path);
        cmd.args([
            "-vn",
            "-sn",
            "-dn",
            "-f",
            "s16le",
            "-ac",
            &self.channels.to_string(),
            "-ar",
            &self.sample_rate.to_string(),
            "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        let Ok(mut child) = cmd.spawn() else {
            return;
        };
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            return;
        };
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let shared = self.shared.clone();
        let max_samples = (self.sample_rate as usize * self.channels as usize * 4).max(4096);
        let _ = thread::Builder::new()
            .name("audio-reader".into())
            .spawn(move || {
                let mut reader = BufReader::new(stdout);
                let mut raw = [0u8; 8192];
                let mut carry: Option<u8> = None;
                loop {
                    if stop2.load(Ordering::Relaxed) {
                        break;
                    }
                    if shared.paused.load(Ordering::Relaxed) {
                        thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    match reader.read(&mut raw) {
                        Ok(0) => {
                            shared.source_ended.store(true, Ordering::Relaxed);
                            break;
                        }
                        Ok(n) => {
                            let mut samples = Vec::with_capacity(n / 2 + 1);
                            decode_s16le(&raw[..n], &mut carry, &mut samples);
                            let mut buf = shared.buffer.lock().unwrap_or_else(|e| e.into_inner());
                            let total = buf.len() + samples.len();
                            if total > max_samples {
                                let excess = total - max_samples;
                                for _ in 0..excess.min(buf.len()) {
                                    buf.pop_front();
                                }
                            }
                            buf.extend(samples);
                        }
                        Err(_) => break,
                    }
                }
            });
        self.child = Some(child);
        self.stop_reader = Some(stop);
        self.started = true;
    }

    pub(crate) fn open(&mut self, path: &Path) {
        self.stop_process();
        self.shared.clear();
        self.path = Some(path.to_path_buf());
        self.shared.paused.store(true, Ordering::Relaxed);
        self.shared.muted.store(false, Ordering::Relaxed);
    }

    pub(crate) fn play(&mut self, start_ms: f64) {
        if self.stream.is_none() || self.path.is_none() {
            return;
        }
        if !self.started {
            self.start_process(start_ms.max(0.0));
        }
        self.shared.paused.store(false, Ordering::Relaxed);
    }

    pub(crate) fn pause(&mut self) {
        self.shared.paused.store(true, Ordering::Relaxed);
    }

    pub(crate) fn seek(&mut self, ms: f64, resume: bool) {
        self.stop_process();
        self.shared.clear();
        if resume {
            self.shared.paused.store(false, Ordering::Relaxed);
            self.start_process(ms.max(0.0));
        } else {
            self.shared.paused.store(true, Ordering::Relaxed);
        }
    }

    /// Current media position derived from consumed audio samples. Returns
    /// `None` while no audio data has played yet or after the source ended so
    /// callers can fall back to wall-clock pacing (silent videos, audio tracks
    /// shorter than the video).
    pub(crate) fn position_ms(&self) -> Option<f64> {
        if self.stream.is_none()
            || !self.started
            || self.shared.source_ended.load(Ordering::Relaxed)
        {
            return None;
        }
        let samples = self.shared.played_samples.load(Ordering::Relaxed);
        samples_to_ms(self.start_ms, samples, self.sample_rate, self.channels)
    }

    pub(crate) fn set_volume(&self, volume: f32) {
        self.shared
            .volume_bits
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub(crate) fn set_muted(&self, muted: bool) {
        self.shared.muted.store(muted, Ordering::Relaxed);
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        self.stop_process();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_s16le_preserves_odd_byte_carry() {
        let mut carry = None;
        let mut out = Vec::new();
        decode_s16le(&[0x00, 0x40, 0x00], &mut carry, &mut out);
        assert_eq!(out.len(), 1);
        assert!((out[0] - 0.5).abs() < 1e-4);
        assert_eq!(carry, Some(0x00));
        out.clear();
        decode_s16le(&[0xC0], &mut carry, &mut out);
        assert_eq!(out.len(), 1);
        assert!((out[0] + 0.5).abs() < 1e-4);
        assert_eq!(carry, None);
    }

    #[test]
    fn audio_clock_converts_samples_and_rejects_zero() {
        assert_eq!(samples_to_ms(100.0, 48_000, 48_000, 2), Some(100.0 + 500.0));
        assert_eq!(samples_to_ms(0.0, 24_000, 48_000, 1), Some(500.0));
        assert_eq!(samples_to_ms(0.0, 0, 48_000, 2), None);
        assert_eq!(samples_to_ms(0.0, 10, 0, 2), None);
    }

    #[test]
    fn shared_volume_is_clamped() {
        let s = AudioShared::new();
        assert!((s.volume() - 1.0).abs() < f32::EPSILON);
        let bits = 2.5f32.to_bits();
        s.volume_bits.store(bits, Ordering::Relaxed);
        assert!((s.volume() - 1.0).abs() < f32::EPSILON);
        let bits = (-1.0f32).to_bits();
        s.volume_bits.store(bits, Ordering::Relaxed);
        assert_eq!(s.volume(), 0.0);
    }
}
