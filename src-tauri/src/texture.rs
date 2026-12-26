//! PNG -> 3DS-Textur (RGBA8, 8x8-Kacheln in Morton-Reihenfolge).
//! Format: u16 Breite, Höhe, Texturbreite, Texturhöhe, danach die Pixel.

const MAX: u32 = 256;

fn offset(x: u32, y: u32, tex_w: u32) -> usize {
    let tile = (y / 8) * (tex_w / 8) + x / 8;
    let (x, y) = (x & 7, y & 7);
    let morton = (x & 1) | ((y & 1) << 1) | ((x & 2) << 1) | ((y & 2) << 2) | ((x & 4) << 2) | ((y & 4) << 3);
    ((tile * 64 + morton) * 4) as usize
}

pub fn encode(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoder = png::Decoder::new(data);
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let (w, h) = (reader.info().width, reader.info().height);
    if w > MAX || h > MAX {
        return Err(format!("{w}x{h} ist zu groß, erlaubt sind höchstens {MAX}x{MAX} Pixel"));
    }
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let channels = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::GrayscaleAlpha => 2,
        other => return Err(format!("Farbformat {other:?} wird nicht unterstützt")),
    };

    let (tex_w, tex_h) = (w.next_power_of_two().max(8), h.next_power_of_two().max(8));
    let mut out = Vec::new();
    for v in [w, h, tex_w, tex_h] {
        out.extend((v as u16).to_le_bytes());
    }
    out.resize(8 + (tex_w * tex_h * 4) as usize, 0);
    for y in 0..h {
        for x in 0..w {
            let p = &buf[((y * w + x) as usize) * channels..][..channels];
            let [r, g, b, a] = if channels == 4 { [p[0], p[1], p[2], p[3]] } else { [p[0], p[0], p[0], p[1]] };
            let at = 8 + offset(x, y, tex_w);
            out[at..at + 4].copy_from_slice(&[a, b, g, r]);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morton_order() {
        assert_eq!(offset(1, 0, 8), 4);
        assert_eq!(offset(0, 1, 8), 8);
        assert_eq!(offset(7, 7, 8), 63 * 4);
        assert_eq!(offset(8, 0, 16), 64 * 4);
        assert_eq!(offset(0, 8, 16), 128 * 4);
    }

    #[test]
    fn encodes_rgb_png() {
        let mut data = Vec::new();
        {
            let mut e = png::Encoder::new(&mut data, 1, 1);
            e.set_color(png::ColorType::Rgb);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(&[10, 20, 30]).unwrap();
        }
        let out = encode(&data).unwrap();
        assert_eq!(out.len(), 8 + 8 * 8 * 4);
        assert_eq!(&out[..12], &[1, 0, 1, 0, 8, 0, 8, 0, 255, 30, 20, 10]);
    }
}
