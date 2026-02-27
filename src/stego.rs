use image::{DynamicImage, GenericImageView, RgbaImage};

const LENGTH_PREFIX: usize = 4;

/// Embeds `payload` into the LSBs of the image's RGB channels.
/// The first 4 bytes written are the payload length (u32 big-endian).
pub fn encode(img: &DynamicImage, payload: &[u8]) -> Result<RgbaImage, String> {
    let (w, h) = img.dimensions();
    let capacity_bytes = (w as usize * h as usize * 3) / 8;

    let total = LENGTH_PREFIX + payload.len();
    if total > capacity_bytes {
        return Err(format!(
            "payload too large: need {total} bytes, image fits {capacity_bytes}"
        ));
    }

    let mut data = Vec::with_capacity(total);
    data.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    data.extend_from_slice(payload);

    let mut out = img.to_rgba8();
    let mut bit_idx = 0usize;
    let total_bits = total * 8;

    for y in 0..h {
        for x in 0..w {
            if bit_idx >= total_bits {
                return Ok(out);
            }
            let mut pixel = out.get_pixel(x, y).0;
            // Embed into R, G, B channels (indices 0, 1, 2), skip A
            for channel in 0..3 {
                if bit_idx >= total_bits {
                    break;
                }
                let byte_pos = bit_idx / 8;
                let bit_pos = 7 - (bit_idx % 8);
                let bit = (data[byte_pos] >> bit_pos) & 1;
                pixel[channel] = (pixel[channel] & 0xFE) | bit;
                bit_idx += 1;
            }
            out.put_pixel(x, y, image::Rgba(pixel));
        }
    }

    Ok(out)
}

/// Extracts hidden data from the LSBs of the image's RGB channels.
/// Reads a 4-byte length prefix, then extracts that many payload bytes.
pub fn decode(img: &DynamicImage) -> Result<Vec<u8>, String> {
    let (w, h) = img.dimensions();
    let capacity_bits = w as usize * h as usize * 3;

    // We need at least 4 bytes (32 bits) for the length prefix
    if capacity_bits < LENGTH_PREFIX * 8 {
        return Err("image too small to contain hidden data".into());
    }

    // First pass: extract the length prefix (4 bytes = 32 bits)
    let mut length_bytes = [0u8; LENGTH_PREFIX];
    let mut bit_idx = 0usize;
    let length_bits = LENGTH_PREFIX * 8;

    'outer: for y in 0..h {
        for x in 0..w {
            let pixel = img.get_pixel(x, y).0;
            for channel in 0..3 {
                if bit_idx >= length_bits {
                    break 'outer;
                }
                let bit = pixel[channel] & 1;
                let byte_pos = bit_idx / 8;
                let bit_pos = 7 - (bit_idx % 8);
                length_bytes[byte_pos] |= bit << bit_pos;
                bit_idx += 1;
            }
        }
    }

    let payload_len = u32::from_be_bytes(length_bytes) as usize;
    let total = LENGTH_PREFIX + payload_len;
    let total_bits = total * 8;

    if total_bits > capacity_bits {
        return Err("image does not contain valid hidden data (length exceeds capacity)".into());
    }

    // Second pass: extract all data (length prefix + payload)
    let mut data = vec![0u8; total];
    bit_idx = 0;

    'outer2: for y in 0..h {
        for x in 0..w {
            let pixel = img.get_pixel(x, y).0;
            for channel in 0..3 {
                if bit_idx >= total_bits {
                    break 'outer2;
                }
                let bit = pixel[channel] & 1;
                let byte_pos = bit_idx / 8;
                let bit_pos = 7 - (bit_idx % 8);
                data[byte_pos] |= bit << bit_pos;
                bit_idx += 1;
            }
        }
    }

    Ok(data[LENGTH_PREFIX..].to_vec())
}
