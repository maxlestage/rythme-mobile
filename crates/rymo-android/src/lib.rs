//! The Android engine of Rythme Mobile.
//!
//! An Android app made by `rymo build android` is this library and the
//! `.ry` files of the app, packed in an APK with Android's NativeActivity:
//! no Java, no Kotlin, no JavaScript. On the phone, `main` writes
//! the files of the app in its folder, runs `app.ry` with the interpreter of
//! Rythme, and shows each frame of `play` or `app` on the whole screen; a
//! touch is a click of the mouse, the keyboard of the phone types.
//!
//! The parts that do not need a phone (the files of the app, fitting a
//! frame on a screen, the colors) are here and are tested on any computer;
//! the rest is in `android.rs`.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::main;
#[cfg(target_os = "android")]
pub use android_activity::AndroidApp;

include!(concat!(env!("OUT_DIR"), "/app_files.rs"));

use std::path::{Path, PathBuf};

/// The size of the stack of the interpreter's thread (Rythme's own choice
/// is 1 GiB on a computer; a phone gets less, and deep recursions still fit).
pub const STACK_SIZE: usize = 256 << 20;

/// Writes the files of the app under `dir` (their folders made) and gives
/// the path of `app.ry`, the program to run.
pub fn unpack(dir: &Path) -> std::io::Result<PathBuf> {
    for (name, content) in FILES {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, content)?;
    }
    Ok(dir.join("app.ry"))
}

/// Runs a program of Rythme from its file, as `rythme app.ry` does: its
/// exit code (0 when it ran to its end).
pub fn run(path: &Path) -> i32 {
    let mut driver = rythme::driver::Driver::new();
    driver.color = false;
    let Some(module) = driver.load_file(path) else { return 1 };
    match driver.execute(&module, rythme::interp::Mode::Run) {
        Ok(_) => 0,
        Err(_) => 1,
    }
}

/// Where a frame of Rythme goes on a screen: as large as it fits, the same
/// shape, in the middle. `scale` is the size of one pixel of the frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub scale: f64,
    pub left: f64,
    pub top: f64,
}

impl Fit {
    /// The place of a frame of `width` × `height` on a screen of `screen_w` × `screen_h`.
    pub fn new(width: usize, height: usize, screen_w: usize, screen_h: usize) -> Fit {
        if width == 0 || height == 0 || screen_w == 0 || screen_h == 0 {
            return Fit { scale: 1.0, left: 0.0, top: 0.0 };
        }
        let scale = (screen_w as f64 / width as f64).min(screen_h as f64 / height as f64);
        let left = (screen_w as f64 - width as f64 * scale) / 2.0;
        let top = (screen_h as f64 - height as f64 * scale) / 2.0;
        Fit { scale, left, top }
    }

    /// The point of the frame under a point of the screen (a touch).
    pub fn to_frame(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.left) / self.scale, (y - self.top) / self.scale)
    }
}

/// A pixel of Rythme (`0x00RRGGBB`) as Android's RGBA_8888 wants it in
/// memory: the bytes R, G, B, A, which a little-endian `u32` reads `0xAABBGGRR`.
pub fn rgba(pixel: u32) -> u32 {
    let r = (pixel >> 16) & 0xff;
    let g = (pixel >> 8) & 0xff;
    let b = pixel & 0xff;
    0xff00_0000 | (b << 16) | (g << 8) | r
}

/// Draws a frame on a screen buffer of `screen_w` × `screen_h` whose rows are
/// `stride` pixels apart, nearest pixel, the bands around it filled with
/// the color of the frame's corner (its background, most of the time).
pub fn blit(pixels: &[u32], width: usize, height: usize, screen: &mut [u32], screen_w: usize, screen_h: usize, stride: usize) -> Fit {
    let fit = Fit::new(width, height, screen_w, screen_h);
    let band = rgba(pixels.first().copied().unwrap_or(0));
    // For each column of the screen, the column of the frame (or none).
    let columns: Vec<Option<usize>> = (0..screen_w)
        .map(|sx| {
            let fx = ((sx as f64 + 0.5 - fit.left) / fit.scale).floor();
            (fx >= 0.0 && (fx as usize) < width).then_some(fx as usize)
        })
        .collect();
    for sy in 0..screen_h {
        let Some(row) = screen.get_mut(sy * stride..sy * stride + screen_w) else { break };
        let fy = ((sy as f64 + 0.5 - fit.top) / fit.scale).floor();
        if fy < 0.0 || fy as usize >= height {
            row.fill(band);
            continue;
        }
        let source = &pixels[fy as usize * width..(fy as usize + 1) * width];
        for (out, column) in row.iter_mut().zip(&columns) {
            *out = match column {
                Some(fx) => rgba(source[*fx]),
                None => band,
            };
        }
    }
    fit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_is_in_the_engine() {
        assert!(FILES.iter().any(|(name, code)| *name == "app.ry" && (code.contains("app(") || code.contains("play("))));
    }

    #[test]
    fn the_files_are_written_and_app_ry_is_the_program() {
        let dir = std::env::temp_dir().join(format!("rymo-unpack-{}", std::process::id()));
        let app = unpack(&dir).unwrap();
        assert_eq!(app, dir.join("app.ry"));
        assert!(std::fs::read_to_string(&app).unwrap().len() > 10);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_frame_fits_in_the_middle_with_its_shape() {
        // 360 × 640 on a phone of 1080 × 2400: three times larger, bands above and below.
        let fit = Fit::new(360, 640, 1080, 2400);
        assert_eq!(fit.scale, 3.0);
        assert_eq!(fit.left, 0.0);
        assert_eq!(fit.top, (2400.0 - 1920.0) / 2.0);
        assert_eq!(fit.to_frame(540.0, 240.0 + 3.0 * 100.0), (180.0, 100.0));
    }

    #[test]
    fn colors_become_rgba_in_memory() {
        assert_eq!(rgba(0x00e62937), 0xff3729e6);
        assert_eq!(rgba(0x00ffffff), 0xffffffff);
    }

    #[test]
    fn blit_scales_and_fills_the_bands() {
        // A frame of 2 × 1: red then blue, on a screen of 4 × 4 with a stride of 5.
        let frame = [0x00ff0000, 0x000000ff];
        let mut screen = vec![0u32; 5 * 4];
        let fit = blit(&frame, 2, 1, &mut screen, 4, 4, 5);
        assert_eq!(fit.scale, 2.0);
        let red = rgba(0x00ff0000);
        let blue = rgba(0x000000ff);
        // Rows 1 and 2 hold the frame, rows 0 and 3 the band (red, the corner's color).
        assert_eq!(&screen[5..9], &[red, red, blue, blue]);
        assert_eq!(&screen[10..14], &[red, red, blue, blue]);
        assert_eq!(&screen[0..4], &[red; 4]);
        // The padding of each row is left alone.
        assert_eq!(screen[4], 0);
    }

    #[test]
    fn the_template_runs_with_replayed_touches() {
        // The app of the template, with its clicks given as data: no screen needed.
        let (_, code) = FILES.iter().find(|(name, _)| *name == "app.ry").unwrap();
        let replay =
            code.replace("app({title: \"Tempo\" width: 360 height: 640}", "print(app({title: \"Tempo\" width: 360 height: 640 events: []}");
        assert_ne!(replay, *code, "the template opens its app as the test expects");
        let replay = format!("{})", replay.trim_end());
        rythme::io::capture();
        let mut driver = rythme::driver::Driver::new();
        driver.color = false;
        let module = driver.load_source("app.ry", &replay, None, Path::new(".")).expect("the template has no errors");
        assert!(driver.execute(&module, rythme::interp::Mode::Run).is_ok());
        let out = rythme::io::take_captured();
        assert!(out.contains("Ok({bpm: 120"), "{out}");
    }
}
