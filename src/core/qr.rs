use std::io::Cursor;

use image::{DynamicImage, ImageBuffer, ImageFormat, Luma};
use qrcode::{Color, EcLevel, QrCode};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrorCorrection {
    Low,
    Medium,
    Quartile,
    High,
}

impl ErrorCorrection {
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::Quartile, Self::High];

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low (7%)",
            Self::Medium => "Medium (15%)",
            Self::Quartile => "Quartile (25%)",
            Self::High => "High (30%)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Low => "L",
            Self::Medium => "M",
            Self::Quartile => "Q",
            Self::High => "H",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Low => "Recovers about 7% of damaged data.",
            Self::Medium => "Recovers about 15% of damaged data.",
            Self::Quartile => "Recovers about 25% of damaged data.",
            Self::High => "Recovers about 30% of damaged data.",
        }
    }

    fn ec_level(self) -> EcLevel {
        match self {
            Self::Low => EcLevel::L,
            Self::Medium => EcLevel::M,
            Self::Quartile => EcLevel::Q,
            Self::High => EcLevel::H,
        }
    }
}

pub fn build_qr_code(
    text: &str,
    error_correction: ErrorCorrection,
) -> (Option<QrCode>, Option<String>) {
    if text.is_empty() {
        return (None, None);
    }

    match QrCode::with_error_correction_level(text.as_bytes(), error_correction.ec_level()) {
        Ok(code) => (Some(code), None),
        Err(error) => (
            None,
            Some(format!(
                "Could not create QR code at this redundancy level: {error}"
            )),
        ),
    }
}

pub fn qr_png_bytes(
    code: &QrCode,
    module_pixels: u32,
    quiet_zone_modules: u32,
) -> Result<Vec<u8>, String> {
    let width = code.width() as u32;
    let pixel_width = (width + quiet_zone_modules * 2) * module_pixels;
    let mut image = ImageBuffer::from_pixel(pixel_width, pixel_width, Luma([255u8]));

    for y in 0..width {
        for x in 0..width {
            if code[(x as usize, y as usize)] != Color::Dark {
                continue;
            }

            let start_x = (x + quiet_zone_modules) * module_pixels;
            let start_y = (y + quiet_zone_modules) * module_pixels;
            for pixel_y in start_y..start_y + module_pixels {
                for pixel_x in start_x..start_x + module_pixels {
                    image.put_pixel(pixel_x, pixel_y, Luma([0u8]));
                }
            }
        }
    }

    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageLuma8(image)
        .write_to(&mut bytes, ImageFormat::Png)
        .map_err(|error| format!("Could not encode PNG: {error}"))?;
    Ok(bytes.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_qr_code_for_text() {
        let (code, error) = build_qr_code("Hello, CrabKnife!", ErrorCorrection::Medium);

        assert!(error.is_none());
        assert!(code.is_some());
    }

    #[test]
    fn empty_text_has_no_error_or_code() {
        let (code, error) = build_qr_code("", ErrorCorrection::Medium);

        assert!(code.is_none());
        assert!(error.is_none());
    }

    #[test]
    fn encodes_png_bytes() {
        let (code, error) = build_qr_code("Hello, CrabKnife!", ErrorCorrection::High);
        let bytes = qr_png_bytes(&code.unwrap(), 4, 4).unwrap();

        assert!(error.is_none());
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}
