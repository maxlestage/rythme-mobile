//! The icon of an app: `icon.png` beside `app.ry` (square, 1024 × 1024 is
//! best), or one that Rythme draws: the first letter of the app's name on a
//! gradient of the colors of Rythme.

use std::path::{Path, PathBuf};

use rythme::window::png;
use rythme::window::raster::{Canvas, Color, text_size};

/// The icon given with the app, if there is one.
pub fn given(dir: &Path) -> Option<PathBuf> {
    Some(dir.join("icon.png")).filter(|p| p.is_file())
}

/// The icon Rythme draws for an app named `name`, `size` pixels wide, as a PNG.
pub fn drawn(name: &str, size: u32) -> Vec<u8> {
    let (top, bottom) = ((0x5b, 0x3c, 0xf5), (0xe6, 0x29, 0x37));
    let mut canvas = Canvas::new(size, size, Color::rgb(top.0, top.1, top.2));
    for row in 0..size {
        let t = row as f64 / (size.max(2) - 1) as f64;
        let mix = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round() as u8;
        canvas.fill_rect(0.0, row as f64, size as f64, 1.0, Color::rgb(mix(top.0, bottom.0), mix(top.1, bottom.1), mix(top.2, bottom.2)));
    }
    let letter: String = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('R').to_uppercase().collect();
    // Half the icon high, a multiple of 8: the font's pixels stay square.
    let height = (size / 2 / 8).max(1) * 8;
    let (w, h) = text_size(&letter, height);
    canvas.text(((size - w) / 2) as f64, ((size - h) / 2) as f64, &letter, height, Color::rgb(255, 255, 255));
    png::encode(&canvas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drawn_icon_is_a_png_of_its_size() {
        let icon = drawn("tempo", 192);
        assert_eq!(&icon[..8], b"\x89PNG\r\n\x1a\n");
        let canvas = png::decode(&icon);
        assert_eq!((canvas.width, canvas.height), (192, 192));
        // The letter is white, in the middle; the corners are the gradient.
        assert_eq!(canvas.pixels[0], 0x5b3cf5);
        assert!(canvas.pixels.contains(&0xffffff));
    }
}
