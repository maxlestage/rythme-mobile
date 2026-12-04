# Changelog

## Unreleased

- **iPhone.** `rymo build ios` makes the `.ipa` (and `--simulator` the app for
  Xcode's simulator) on a Mac, without an Xcode project: `rymo-ios`, the engine
  in Rust on UIKit (objc2), shows `app` and `play` full screen out of the notch;
  a touch is a click, two fingers show the keyboard. Signed for TestFlight with
  the certificate and profile given, ad hoc otherwise.
- The workflow of `rymo new` (`app.yml`) builds the APK on Linux and the IPA on
  GitHub's Macs, sends it to TestFlight when the secrets are there, and puts
  both in one release.
- **Icons**: `icon.png` beside `app.ry`, or one that Rythme draws.
- `rymo-engine`: what the Android and iOS engines share.
- `rymo doctor [android|ios]`.

## 0.1.0 (2026-12-04)

- `rymo`: `new`, `check`, `test`, `run`, `build android`, `doctor`, `version`.
- `rymo-android`: the engine on Android's NativeActivity, in Rust: `app` and
  `play` full screen, touches as the mouse, the keyboard of the phone, the back
  button. min SDK 26, target SDK 37, arm64.
- The template Tempo, and its GitHub workflow that publishes the APK.
- The site: Rythme and Facile, French, English and Spanish, a PWA.
