//! Minimal PNG decoder (8-bit, non-interlaced) for Kitty Graphics Protocol.
//!
//! SPDX-License-Identifier: MPL-2.0

fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i32 + b as i32 - c as i32;
    let pa = (p - a as i32).abs();
    let pb = (p - b as i32).abs();
    let pc = (p - c as i32).abs();
    if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c }
}

/// Decode a PNG file into straight-alpha RGBA8. Supports bit depth 8,
/// non-interlaced images with color types 0, 2, 3, 4 and 6.
pub fn decode(data: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    if data.len() < 8 || &data[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("bad PNG signature".into());
    }
    let mut pos = 8usize;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut bit_depth = 8u8;
    let mut color_type = 0u8;
    let mut interlace = 0u8;
    let mut palette: Vec<u8> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    let mut idat: Vec<u8> = Vec::new();
    while pos + 12 <= data.len() {
        let len = be32(&data[pos..pos + 4]) as usize;
        let typ = &data[pos + 4..pos + 8];
        let start = pos + 8;
        let end = start.checked_add(len).ok_or("PNG chunk overflow")?;
        if end + 4 > data.len() {
            return Err("truncated PNG chunk".into());
        }
        let body = &data[start..end];
        match typ {
            b"IHDR" if len >= 13 => {
                width = be32(&body[0..4]);
                height = be32(&body[4..8]);
                bit_depth = body[8];
                color_type = body[9];
                if body[10] != 0 || body[11] != 0 {
                    return Err("unsupported PNG compression/filter".into());
                }
                interlace = body[12];
            }
            b"PLTE" => palette = body.to_vec(),
            b"tRNS" => trns = body.to_vec(),
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        pos = end + 4;
    }
    if width == 0 || height == 0 {
        return Err("PNG missing IHDR".into());
    }
    if bit_depth != 8 {
        return Err(format!("unsupported PNG bit depth {bit_depth}"));
    }
    if interlace != 0 {
        return Err("interlaced PNG not supported".into());
    }
    let channels = match color_type {
        0 => 1usize,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => return Err(format!("unsupported PNG color type {color_type}")),
    };
    let w = width as usize;
    let h = height as usize;
    if w > 8192 || h > 8192 || (w as u64) * (h as u64) > 32 * 1024 * 1024 {
        return Err("PNG dimensions too large".into());
    }
    let stride = w.checked_mul(channels).ok_or("PNG dimensions overflow")?;
    let expected = h
        .checked_mul(stride + 1)
        .ok_or("PNG dimensions overflow")?;
    let mut raw = vec![0u8; expected];
    let mut dest_len: libz_sys::uLongf = expected as _;
    let rc = unsafe {
        libz_sys::uncompress(
            raw.as_mut_ptr(),
            &mut dest_len,
            idat.as_ptr(),
            idat.len() as _,
        )
    };
    if rc != 0 || dest_len as usize != expected {
        return Err(format!("PNG inflate failed (rc={rc})"));
    }
    let mut pixels = vec![0u8; h * stride];
    for row in 0..h {
        let src = &raw[row * (stride + 1)..(row + 1) * (stride + 1)];
        let filter = src[0];
        let line = &src[1..];
        for x in 0..stride {
            let a = if x >= channels { pixels[row * stride + x - channels] } else { 0 };
            let b = if row > 0 { pixels[(row - 1) * stride + x] } else { 0 };
            let c = if row > 0 && x >= channels { pixels[(row - 1) * stride + x - channels] } else { 0 };
            let v = match filter {
                0 => line[x],
                1 => line[x].wrapping_add(a),
                2 => line[x].wrapping_add(b),
                3 => line[x].wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => line[x].wrapping_add(paeth(a, b, c)),
                _ => return Err(format!("bad PNG filter {filter}")),
            };
            pixels[row * stride + x] = v;
        }
    }
    let mut rgba = vec![0u8; w * h * 4];
    match color_type {
        6 => rgba.copy_from_slice(&pixels),
        2 => crate::simd::rgb_to_rgba(&pixels, &mut rgba),
        0 => {
            for i in 0..w * h {
                let g = pixels[i];
                rgba[i * 4] = g;
                rgba[i * 4 + 1] = g;
                rgba[i * 4 + 2] = g;
                rgba[i * 4 + 3] = 255;
            }
        }
        4 => {
            for i in 0..w * h {
                let g = pixels[i * 2];
                let a = pixels[i * 2 + 1];
                rgba[i * 4] = g;
                rgba[i * 4 + 1] = g;
                rgba[i * 4 + 2] = g;
                rgba[i * 4 + 3] = a;
            }
        }
        3 => {
            if palette.is_empty() {
                return Err("indexed PNG without palette".into());
            }
            for i in 0..w * h {
                let idx = pixels[i] as usize;
                if idx * 3 + 2 >= palette.len() {
                    return Err("PNG palette index out of range".into());
                }
                rgba[i * 4] = palette[idx * 3];
                rgba[i * 4 + 1] = palette[idx * 3 + 1];
                rgba[i * 4 + 2] = palette[idx * 3 + 2];
                rgba[i * 4 + 3] = trns.get(idx).copied().unwrap_or(255);
            }
        }
        _ => return Err("unsupported PNG color type".into()),
    }
    Ok((width, height, rgba))
}
