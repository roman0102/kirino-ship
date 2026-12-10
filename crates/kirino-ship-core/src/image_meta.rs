use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageFormat {
    Png,
    Jpeg,
    Gif,
    Webp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageDimensions {
    pub width: u32,
    pub height: u32,
    pub format: ImageFormat,
    pub size_bytes: u64,
}

/// Pure-Rust zero-dependency image header parser supporting PNG, JPEG, GIF, and WebP.
pub fn inspect_image_file(path: &Path) -> Result<ImageDimensions> {
    let meta = std::fs::metadata(path)
        .with_context(|| format!("Failed to stat image file: {}", path.display()))?;
    let size_bytes = meta.len();
    let mut f = File::open(path)
        .with_context(|| format!("Failed to open image file: {}", path.display()))?;
    // Read up to 64 KiB for header markers (handles EXIF-heavy JPEGs safely).
    let mut buf = vec![0u8; usize::min(size_bytes as usize, 65536)];
    let n = f.read(&mut buf)?;
    buf.truncate(n);

    if let Some((w, h)) = parse_png(&buf) {
        return Ok(ImageDimensions {
            width: w,
            height: h,
            format: ImageFormat::Png,
            size_bytes,
        });
    }
    if let Some((w, h)) = parse_gif(&buf) {
        return Ok(ImageDimensions {
            width: w,
            height: h,
            format: ImageFormat::Gif,
            size_bytes,
        });
    }
    if let Some((w, h)) = parse_webp(&buf) {
        return Ok(ImageDimensions {
            width: w,
            height: h,
            format: ImageFormat::Webp,
            size_bytes,
        });
    }
    if let Some((w, h)) = parse_jpeg(&buf) {
        return Ok(ImageDimensions {
            width: w,
            height: h,
            format: ImageFormat::Jpeg,
            size_bytes,
        });
    }

    Err(anyhow!(
        "Unsupported or corrupted image header: {}",
        path.display()
    ))
}

fn parse_png(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 24 || &b[0..8] != b"\x89PNG\r\n\x1a\n" || &b[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes([b[16], b[17], b[18], b[19]]);
    let h = u32::from_be_bytes([b[20], b[21], b[22], b[23]]);
    Some((w, h))
}

fn parse_gif(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 10 || (&b[0..6] != b"GIF87a" && &b[0..6] != b"GIF89a") {
        return None;
    }
    let w = u16::from_le_bytes([b[6], b[7]]) as u32;
    let h = u16::from_le_bytes([b[8], b[9]]) as u32;
    Some((w, h))
}

fn parse_webp(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 30 || &b[0..4] != b"RIFF" || &b[8..12] != b"WEBP" {
        return None;
    }
    match &b[12..16] {
        b"VP8X" if b.len() >= 30 => {
            let w = 1 + (b[24] as u32 | ((b[25] as u32) << 8) | ((b[26] as u32) << 16));
            let h = 1 + (b[27] as u32 | ((b[28] as u32) << 8) | ((b[29] as u32) << 16));
            Some((w, h))
        }
        b"VP8 " if b.len() >= 30 => {
            let w = (u16::from_le_bytes([b[26], b[27]]) & 0x3FFF) as u32;
            let h = (u16::from_le_bytes([b[28], b[29]]) & 0x3FFF) as u32;
            Some((w, h))
        }
        b"VP8L" if b.len() >= 25 => {
            let bits = u32::from_le_bytes([b[21], b[22], b[23], b[24]]);
            let w = (bits & 0x3FFF) + 1;
            let h = ((bits >> 14) & 0x3FFF) + 1;
            Some((w, h))
        }
        _ => None,
    }
}

fn parse_jpeg(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 4 || b[0] != 0xFF || b[1] != 0xD8 {
        return None;
    }
    let mut i = 2usize;
    while i + 4 < b.len() {
        if b[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < b.len() && b[i] == 0xFF {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let marker = b[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if i + 2 > b.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([b[i], b[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > b.len() {
            break;
        }
        // SOF0..SOF3, SOF5..SOF7, SOF9..SOF11, SOF13..SOF15
        let is_sof = matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        );
        if is_sof && seg_len >= 7 {
            let h = u16::from_be_bytes([b[i + 3], b[i + 4]]) as u32;
            let w = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
            return Some((w, h));
        }
        i += seg_len;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn parses_png_dimensions() {
        let mut f = NamedTempFile::new().unwrap();
        let mut hdr = Vec::new();
        hdr.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        hdr.extend_from_slice(&13u32.to_be_bytes());
        hdr.extend_from_slice(b"IHDR");
        hdr.extend_from_slice(&630u32.to_be_bytes());
        hdr.extend_from_slice(&500u32.to_be_bytes());
        hdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        f.write_all(&hdr).unwrap();

        let dim = inspect_image_file(f.path()).unwrap();
        assert_eq!(dim.width, 630);
        assert_eq!(dim.height, 500);
        assert_eq!(dim.format, ImageFormat::Png);
    }

    #[test]
    fn parses_gif_dimensions() {
        let mut f = NamedTempFile::new().unwrap();
        let mut hdr = Vec::new();
        hdr.extend_from_slice(b"GIF89a");
        hdr.extend_from_slice(&960u16.to_le_bytes());
        hdr.extend_from_slice(&280u16.to_le_bytes());
        f.write_all(&hdr).unwrap();

        let dim = inspect_image_file(f.path()).unwrap();
        assert_eq!(dim.width, 960);
        assert_eq!(dim.height, 280);
        assert_eq!(dim.format, ImageFormat::Gif);
    }
}
