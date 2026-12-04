# Roadmap

## Now (0.1)

- `rymo new`, `check`, `test`, `run`, `build android`, `build ios`, `doctor`.
- The Android engine: `app` and `play` full screen, touch, keyboard, back button.
- The iOS engine: the same, with UIKit, out of the notch.
- The icon: `icon.png`, or one drawn by Rythme.
- The GitHub workflow: the APK and the IPA in the Releases at each push, from
  a phone; TestFlight with an Apple Developer account.

## Next

- **Errors on the phone.** A mistake found while the app runs is shown on
  the screen, not only in the logs. (`rymo check` already finds the others
  before the build.)
- **Text input.** The keyboard of the phone opens by itself on a `text_field`
  (today: two fingers).
- **Android App Bundle** (`.aab`) and a signing key of your own, for Google Play.
- **Emulators**: `RYMO_TARGETS=x86_64-linux-android` already works; a
  `rymo run android` that installs on a connected phone.

- **iOS signing from a phone**: a workflow that makes the certificate and the
  profile with the App Store Connect API, from the key alone.
- **iOS scenes**: UIKit's scene life cycle, which Apple will require after iOS 26.

## Later

- Sounds, vibration, storage of the app's data between launches.
