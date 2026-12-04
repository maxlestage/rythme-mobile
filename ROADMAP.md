# Roadmap

## Now (0.1)

- `rymo new`, `check`, `test`, `run`, `build android`, `doctor`.
- The Android engine: `app` and `play` full screen, touch, keyboard, back button.
- The GitHub workflow: an APK in the Releases at each push, from a phone.

## Next

- **Errors on the phone.** A mistake found while the app runs is shown on
  the screen, not only in the logs. (`rymo check` already finds the others
  before the build.)
- **Icons.** `icon.png` beside `app.ry` becomes the icon of the app.
- **Text input.** The keyboard of the phone opens by itself on a `text_field`
  (today: two fingers).
- **Android App Bundle** (`.aab`) and a signing key of your own, for Google Play.
- **Emulators**: `RYMO_TARGETS=x86_64-linux-android` already works; a
  `rymo run android` that installs on a connected phone.

## Later

- **iOS.** The engine is written to run on any screen (`rythme::window::Screen`);
  iOS needs a Mac (or a macOS runner on GitHub Actions) and an Apple developer
  account to sign. Until then, the site installs on an iPhone as a PWA.
- Sounds, vibration, storage of the app's data between launches.
