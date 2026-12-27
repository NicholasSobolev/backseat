//! A captured window, held in memory only.

use base64::{engine::general_purpose::STANDARD, Engine};
use image::{codecs::jpeg::JpegEncoder, imageops, RgbImage};

pub struct Frame(pub RgbImage);

const GRID: u32 = 64;
/// How far a cell's brightness (0-255) must move to count as different.
const CELL_CHANGE: i16 = 10;
/// How many of the 4096 cells must differ. A blinking cursor or a clock changes only a few.
const CHANGED_CELLS: usize = 40;

/// A tiny grey copy, enough to notice change and far too small to read.
#[derive(Clone, PartialEq)]
pub struct Fingerprint(Vec<u8>);

impl Frame {
    pub fn fingerprint(&self) -> Fingerprint {
        let small = imageops::thumbnail(&self.0, GRID, GRID);
        Fingerprint(imageops::grayscale(&small).into_raw())
    }

    pub fn to_jpeg_data_url(&self) -> Result<String, image::ImageError> {
        let mut jpeg = Vec::new();
        JpegEncoder::new_with_quality(&mut jpeg, 80).encode_image(&self.0)?;
        Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(jpeg)))
    }
}

impl Fingerprint {
    pub fn differs_from(&self, other: &Fingerprint) -> bool {
        let changed = self
            .0
            .iter()
            .zip(&other.0)
            .filter(|(a, b)| (**a as i16 - **b as i16).abs() >= CELL_CHANGE)
            .count();
        changed >= CHANGED_CELLS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn screen() -> RgbImage {
        RgbImage::from_pixel(1280, 800, Rgb([30, 30, 30]))
    }
    fn paint(image: &mut RgbImage, x: u32, y: u32, w: u32, h: u32) {
        for px in x..x + w {
            for py in y..y + h {
                image.put_pixel(px, py, Rgb([230, 230, 230]));
            }
        }
    }
    fn changed(after: RgbImage) -> bool {
        Frame(after).fingerprint().differs_from(&Frame(screen()).fingerprint())
    }

    #[test]
    fn ignores_small_flickers() {
        assert!(!changed(screen()));
        let mut cursor = screen();
        paint(&mut cursor, 400, 300, 2, 18);
        paint(&mut cursor, 1200, 5, 60, 14); // a clock
        assert!(!changed(cursor));
    }

    #[test]
    fn notices_a_few_new_lines_of_text() {
        let mut typed = screen();
        for line in 0..4 {
            for glyph in 0..60 {
                paint(&mut typed, 200 + glyph * 9, 300 + line * 22, 4, 12);
            }
        }
        assert!(changed(typed));
    }
}
