//! The Android engine of Rythme Mobile.
//!
//! An Android app made by `rymo build android` is this library and the
//! `.ry` files of the app, packed in an APK with Android's NativeActivity:
//! no Java, no Kotlin, no JavaScript. On the phone, `main` writes the files
//! of the app in its folder, runs `app.ry` with the interpreter of Rythme
//! (rymo-engine), and shows each frame of `play` or `app` on the whole
//! screen; a touch is a click of the mouse, the keyboard of the phone types.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::main;
#[cfg(target_os = "android")]
pub use android_activity::AndroidApp;

pub use rymo_engine::{FILES, Fit, blit, rgba};
