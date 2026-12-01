//! QR code PNG for the 2FA setup page (segno `scale=5`, quiet zone 4). The secret is random per
//! enrolment, so the image bytes were never comparable; only its content matters.

use std::io::Write;

use base64::Engine;

pub fn png_data_uri(text: &str) -> String {
    let code = qrcode::QrCode::new(text.as_bytes()).expect("TOTP URIs fit in a QR code");
    let width = code.width();
    let colors = code.to_colors();
    let (scale, border) = (5usize, 4usize);
    let size = (width + 2 * border) * scale;
    let mut raw = Vec::with_capacity(size * (size + 1));
    for y in 0..size {
        raw.push(0u8);
        for x in 0..size {
            let (mx, my) = (
                (x / scale) as isize - border as isize,
                (y / scale) as isize - border as isize,
            );
            let dark = mx >= 0
                && my >= 0
                && (mx as usize) < width
                && (my as usize) < width
                && colors[my as usize * width + mx as usize] == qrcode::Color::Dark;
            raw.push(if dark { 0 } else { 255 });
        }
    }
    let mut png = Vec::new();
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(size as u32).to_be_bytes());
    ihdr.extend_from_slice(&(size as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 0, 0, 0, 0]);
    chunk(&mut png, b"IHDR", &ihdr);
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(&raw).expect("in-memory zlib");
    chunk(&mut png, b"IDAT", &z.finish().expect("in-memory zlib"));
    chunk(&mut png, b"IEND", &[]);
    format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    )
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = !crc32(data, crc32(kind, 0xFFFF_FFFF));
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(data: &[u8], mut crc: u32) -> u32 {
    for b in data {
        crc ^= u32::from(*b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
        }
    }
    crc
}
