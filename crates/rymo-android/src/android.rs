//! The phone: Android's NativeActivity, through the crate android-activity.
//!
//! [`main`] is called by Android (through `android_main`) on a thread of its own. It writes
//! the files of the app, starts the interpreter of Rythme on another thread,
//! and then shows on the screen of the phone what `play` and `app` draw,
//! with [`Phone`], the screen Rythme is given in place of a window.
//!
//! - A touch is the mouse: a finger down is the button down, where it is.
//! - Two fingers at once show or hide the keyboard of the phone; its keys
//!   are typed in the `text_field` that has the focus.
//! - The back button closes the app, as closing a window does.

use std::time::Duration;

use android_activity::input::{InputEvent, KeyAction, KeyMapChar, Keycode, MotionAction};
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use ndk::hardware_buffer_format::HardwareBufferFormat;
use ndk::native_window::NativeWindow;
use rythme::window::{Input, Key, Screen};

use crate::{Fit, STACK_SIZE, blit, run, unpack};

/// Runs the app on the phone: called by the `android_main` of the project
/// that `rymo build android` writes.
pub fn main(app: AndroidApp) {
    let dir = app.internal_data_path().unwrap_or_else(std::env::temp_dir).join("app");
    let path = match unpack(&dir) {
        Ok(path) => path,
        Err(_) => return,
    };
    let main = rythme::window::claim_main_thread_for_screens();
    let finished = main.finished();
    let child = std::thread::Builder::new().name("rythme".into()).stack_size(STACK_SIZE).spawn(move || {
        let _finished = finished;
        run(&path)
    });
    let Ok(child) = child else { return };
    // The window of `play` or `app` is the whole screen of the phone, once it is there.
    main.serve_with(child, move |_title, _width, _height| Ok(Phone::new(app.clone())));
    // Returning finishes the activity: the app is closed.
}

/// The screen of the phone, as Rythme sees it.
struct Phone {
    app: AndroidApp,
    window: Option<NativeWindow>,
    open: bool,
    /// Where the last frame was put on the screen, to turn touches into its pixels.
    fit: Fit,
    /// The finger, in pixels of the screen.
    finger: Option<(f64, f64)>,
    down: bool,
    /// A finger came down since the last frame (a tap shorter than a frame still clicks).
    tapped: bool,
    keyboard: bool,
    pressed: Vec<Key>,
    released: Vec<Key>,
    typed: String,
}

impl Phone {
    fn new(app: AndroidApp) -> Phone {
        let mut phone = Phone {
            app,
            window: None,
            open: true,
            fit: Fit::new(1, 1, 1, 1),
            finger: None,
            down: false,
            tapped: false,
            keyboard: false,
            pressed: Vec::new(),
            released: Vec::new(),
            typed: String::new(),
        };
        // Waits for the screen: Android gives it a little after the start.
        while phone.open && phone.window.is_none() {
            phone.poll(None);
        }
        phone
    }

    /// Reads what Android says, waiting at most `timeout` (`None`: until something happens).
    fn poll(&mut self, timeout: Option<Duration>) {
        let app = self.app.clone();
        let mut input = false;
        app.poll_events(timeout, |event| match event {
            PollEvent::Main(MainEvent::InitWindow { .. }) => self.window = self.app.native_window(),
            PollEvent::Main(MainEvent::TerminateWindow { .. }) => self.window = None,
            PollEvent::Main(MainEvent::Destroy) => self.open = false,
            PollEvent::Main(MainEvent::InputAvailable) => input = true,
            _ => input = true,
        });
        if input {
            self.read_input();
        }
    }

    fn read_input(&mut self) {
        let app = self.app.clone();
        let Ok(mut events) = app.input_events_iter() else { return };
        while events.next(|event| self.input(event)) {}
    }

    fn input(&mut self, event: &InputEvent) -> InputStatus {
        match event {
            InputEvent::MotionEvent(motion) => {
                let pointer = motion.pointer_at_index(motion.pointer_index());
                self.finger = Some((pointer.x() as f64, pointer.y() as f64));
                match motion.action() {
                    MotionAction::Down => {
                        self.down = true;
                        self.tapped = true;
                    }
                    MotionAction::Up | MotionAction::Cancel => self.down = false,
                    MotionAction::PointerDown => {
                        // A second finger: the keyboard, shown or hidden; no click.
                        self.down = false;
                        self.keyboard = !self.keyboard;
                        if self.keyboard {
                            self.app.show_soft_input(true);
                        } else {
                            self.app.hide_soft_input(false);
                        }
                    }
                    _ => {}
                }
                InputStatus::Handled
            }
            InputEvent::KeyEvent(key) => {
                let code = key.key_code();
                if code == Keycode::Back {
                    if key.action() == KeyAction::Up {
                        self.open = false;
                    }
                    return InputStatus::Handled;
                }
                let character =
                    self.app.device_key_character_map(key.device_id()).ok().and_then(|map| map.get(code, key.meta_state()).ok()).and_then(
                        |c| match c {
                            KeyMapChar::Unicode(c) => Some(c),
                            _ => None,
                        },
                    );
                let name = key_of(code, character);
                match key.action() {
                    KeyAction::Down => {
                        if let Some(c) = character.filter(|c| !c.is_control()) {
                            self.typed.push(c);
                        }
                        if let Some(name) = name {
                            self.pressed.push(name);
                        }
                    }
                    KeyAction::Up => {
                        if let Some(name) = name {
                            self.released.push(name);
                        }
                    }
                    _ => {}
                }
                InputStatus::Handled
            }
            InputEvent::TextEvent(state) => {
                self.typed.push_str(&state.text);
                InputStatus::Handled
            }
            _ => InputStatus::Unhandled,
        }
    }
}

/// A key of the phone as Rythme names it, as the keys of a computer.
fn key_of(code: Keycode, character: Option<char>) -> Option<Key> {
    let named = |n| Some(Key::Named(n));
    match code {
        Keycode::Del => named("backspace"),
        Keycode::ForwardDel => named("delete"),
        Keycode::Enter | Keycode::NumpadEnter => named("enter"),
        Keycode::Space => named("space"),
        Keycode::Tab => named("tab"),
        Keycode::Escape => named("escape"),
        Keycode::DpadLeft => named("left"),
        Keycode::DpadRight => named("right"),
        Keycode::DpadUp => named("up"),
        Keycode::DpadDown => named("down"),
        Keycode::MoveHome => named("home"),
        Keycode::MoveEnd => named("end"),
        _ => character.filter(char::is_ascii_alphanumeric).map(|c| Key::Char(c.to_ascii_lowercase())),
    }
}

impl Screen for Phone {
    fn frame(&mut self, pixels: &[u32], width: usize, height: usize) -> Input {
        // The events of this frame, without waiting; with no screen (the app
        // is in the background), waits for it to come back.
        self.poll(Some(Duration::ZERO));
        while self.open && self.window.is_none() {
            self.poll(None);
        }
        if let Some(window) = &self.window {
            let _ = window.set_buffers_geometry(0, 0, Some(HardwareBufferFormat::R8G8B8A8_UNORM));
            if let Ok(mut buffer) = window.lock(None) {
                let (w, h, stride) = (buffer.width(), buffer.height(), buffer.stride());
                let bits = buffer.bits() as *mut u32;
                // Safety: the locked buffer holds `stride × height` pixels of 4 bytes, ours until the guard drops.
                let screen = unsafe { std::slice::from_raw_parts_mut(bits, stride * h) };
                self.fit = blit(pixels, width, height, screen, w, h, stride);
            }
        }
        let mouse_down = self.down || std::mem::take(&mut self.tapped);
        Input {
            open: self.open,
            repeated: self.pressed.clone(),
            pressed: std::mem::take(&mut self.pressed),
            released: std::mem::take(&mut self.released),
            down: Vec::new(),
            typed: std::mem::take(&mut self.typed),
            mouse: self.finger.map(|(x, y)| self.fit.to_frame(x, y)),
            mouse_down,
        }
    }
}
