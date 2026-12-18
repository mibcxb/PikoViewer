//! GIF frame decoding.

use std::io::{BufReader, Cursor, Read, Seek};
use std::path::Path;
use std::time::Duration;

use egui::ColorImage;

use crate::archive::ArchiveService;

pub(crate) fn decode_gif(
    path: &Path,
    archive: &ArchiveService,
) -> Option<Vec<(Duration, ColorImage)>> {
    if crate::paths::is_archive_entry(path) {
        let bytes = archive.read_entry_bytes_of_path(path)?;
        return decode_gif_reader(Cursor::new(bytes.as_slice()));
    }
    if crate::remote::is_remote_path(path) {
        let bytes = crate::paths::file_bytes(path)?;
        return decode_gif_reader(Cursor::new(bytes.as_slice()));
    }
    let file = std::fs::File::open(crate::paths::io_path(path)).ok()?;
    decode_gif_reader(BufReader::new(file))
}

fn decode_gif_reader<R: Read + Seek>(reader: R) -> Option<Vec<(Duration, ColorImage)>> {
    use image::AnimationDecoder;
    let dec = image::codecs::gif::GifDecoder::new(BufReader::new(reader)).ok()?;
    let mut frames: Vec<(Duration, ColorImage)> = Vec::new();
    let mut total_bytes = 0usize;
    for fr in dec.into_frames() {
        let f = match fr {
            Ok(f) => f,
            Err(_) => break,
        };
        let mut delay: Duration = f.delay().into();
        if delay.is_zero() {
            delay = Duration::from_millis(100);
        }
        let buffer = f.into_buffer();
        let (w, h) = buffer.dimensions();
        if w == 0 || h == 0 {
            continue;
        }
        let ci = if w > 1000 || h > 1000 {
            let (tw, th) = if w >= h {
                (1000u32, (1000 * h) / w)
            } else {
                ((1000 * w) / h, 1000u32)
            };
            let sm = image::imageops::thumbnail(&buffer, tw.max(1), th.max(1));
            let (sw, sh) = sm.dimensions();
            ColorImage::from_rgba_unmultiplied([sw as usize, sh as usize], sm.as_raw())
        } else {
            ColorImage::from_rgba_unmultiplied([w as usize, h as usize], buffer.as_raw())
        };
        total_bytes += ci.width() * ci.height() * 4;
        if total_bytes > 128 * 1024 * 1024 {
            break;
        }
        frames.push((delay, ci));
        if frames.len() >= 300 {
            break;
        }
    }
    if frames.is_empty() {
        None
    } else {
        Some(frames)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::ArchiveService;
    use crate::paths::archive_entry_path;
    use std::io::Write;

    const TINY_GIF: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;";

    #[test]
    fn decodes_gif_inside_archive() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("anim.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("a.gif", opts).unwrap();
            zw.write_all(TINY_GIF).unwrap();
            zw.finish().unwrap();
        }
        let svc = ArchiveService::new();
        let entry = archive_entry_path(&zip_path, "", "a.gif");
        let frames = decode_gif(&entry, &svc).expect("archive gif should decode");
        assert!(!frames.is_empty());
    }
}
