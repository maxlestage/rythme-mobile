//! The iOS engine of Rythme Mobile.
//!
//! An iOS app made by `rymo build ios` is a program of a few lines that
//! calls [`main`], and the `.ry` files of the app, put inside by
//! rymo-engine: no Swift, no Objective-C, no Xcode project. UIKit is driven
//! from Rust (the crates objc2): each frame of `play` or `app` becomes the
//! picture of a layer, as large as the screen allows without the notch;
//! a touch is a click of the mouse, two fingers show or hide the keyboard.
//!
//! The parts that do not need an iPhone (what a finger and the keyboard
//! did, as Rythme reads it) are here and are tested on any computer; the
//! rest is in `ios.rs`.

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub use ios::main;

use rythme::window::{Input, Key};

pub use rymo_engine::{FILES, Fit};

/// What the fingers and the keyboard did since the last frame. UIKit fills
/// it on the main thread; Rythme empties it at each frame.
#[derive(Debug, Default)]
pub struct Touches {
    /// The finger, in pixels of the frame.
    pub finger: Option<(f64, f64)>,
    pub down: bool,
    /// A finger came down since the last frame: a tap shorter than a frame still clicks.
    pub tapped: bool,
    pub typed: String,
    pub pressed: Vec<Key>,
    pub released: Vec<Key>,
}

impl Touches {
    /// A finger comes down, moves or goes up at `at` (in pixels of the frame).
    pub fn finger_down(&mut self, at: (f64, f64)) {
        self.finger = Some(at);
        self.down = true;
        self.tapped = true;
    }

    pub fn finger_moved(&mut self, at: (f64, f64)) {
        self.finger = Some(at);
    }

    pub fn finger_up(&mut self, at: (f64, f64)) {
        self.finger = Some(at);
        self.down = false;
    }

    /// A second finger: no click.
    pub fn cancel(&mut self) {
        self.down = false;
        self.tapped = false;
    }

    /// Text typed on the keyboard of the phone: the characters, and the keys
    /// a computer would have pressed for them (`enter`, `space`, letters).
    pub fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            if !c.is_control() {
                self.typed.push(c);
            }
            if let Some(key) = key_of_char(c) {
                self.pressed.push(key.clone());
                self.released.push(key);
            }
        }
    }

    /// The key that erases.
    pub fn backspace(&mut self) {
        self.pressed.push(Key::Named("backspace"));
        self.released.push(Key::Named("backspace"));
    }

    /// What Rythme reads for this frame; the taps and keys are then forgotten.
    pub fn take(&mut self) -> Input {
        Input {
            open: true,
            repeated: self.pressed.clone(),
            pressed: std::mem::take(&mut self.pressed),
            released: std::mem::take(&mut self.released),
            down: Vec::new(),
            typed: std::mem::take(&mut self.typed),
            mouse: self.finger,
            mouse_down: self.down || std::mem::take(&mut self.tapped),
        }
    }
}

/// A character typed, as the key of a computer that types it.
pub fn key_of_char(c: char) -> Option<Key> {
    match c {
        '\n' | '\r' => Some(Key::Named("enter")),
        ' ' => Some(Key::Named("space")),
        '\t' => Some(Key::Named("tab")),
        c if c.is_ascii_alphanumeric() => Some(Key::Char(c.to_ascii_lowercase())),
        _ => None,
    }
}

/// The pixels of a frame as bytes in memory, which CoreGraphics reads as
/// 32-bit little-endian pixels whose highest byte is skipped: `0x00RRGGBB`,
/// Rythme's own pixels, without any change.
pub fn bytes(pixels: &[u32]) -> Vec<u8> {
    pixels.iter().flat_map(|p| p.to_le_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(k: &Key) -> String {
        match k {
            Key::Char(c) => c.to_string(),
            Key::Named(n) => n.to_string(),
        }
    }

    #[test]
    fn a_tap_shorter_than_a_frame_still_clicks() {
        let mut t = Touches::default();
        t.finger_down((10.0, 20.0));
        t.finger_up((10.0, 20.0));
        let first = t.take();
        assert!(first.mouse_down);
        assert_eq!(first.mouse, Some((10.0, 20.0)));
        assert!(!t.take().mouse_down, "then the finger is up");
    }

    #[test]
    fn a_second_finger_does_not_click() {
        let mut t = Touches::default();
        t.finger_down((1.0, 1.0));
        t.cancel();
        assert!(!t.take().mouse_down);
    }

    #[test]
    fn the_keyboard_types_and_presses_keys() {
        let mut t = Touches::default();
        t.type_text("Hé 2\n");
        t.backspace();
        let input = t.take();
        assert_eq!(input.typed, "Hé 2");
        let pressed: Vec<String> = input.pressed.iter().map(name).collect();
        assert_eq!(pressed, ["h", "space", "2", "enter", "backspace"]);
        assert_eq!(input.released.len(), 5);
        assert!(t.take().typed.is_empty());
    }

    #[test]
    fn pixels_go_to_coregraphics_unchanged() {
        assert_eq!(bytes(&[0x00e62937]), [0x37, 0x29, 0xe6, 0x00]);
    }
}
