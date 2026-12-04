# Rythme Mobile

**Mobile apps in a single Rythme file, for Android and iPhone.** The tool and
the engines are written in Rust: no Java, no Kotlin, no Swift, no JavaScript,
no Xcode project, no configuration file.

**Site: [https://rythme-mobile-37469adf32a8.herokuapp.com](https://rythme-mobile-37469adf32a8.herokuapp.com)** · [Français](README.fr.md) · [Español](README.es.md)

```rythme
# Tempo: a mobile app in Rythme.
type Msg = Faster | Slower | Toggle | Tap

fn step(s msg) = match msg
  Faster -> {..s bpm: constrain(s.bpm + 10 40 200)}
  Slower -> {..s bpm: constrain(s.bpm - 10 40 200)}
  Toggle -> {..s playing: not s.playing}
  Tap -> {..s taps: s.taps + 1}
end

fn view(s) = [
  label("Tempo")
  label("{s.bpm} BPM")
  row([button("-" Slower) button("+" Faster)])
  button((if s.playing then "Pause" else "Play") Toggle)
  button("Tap: {s.taps}" Tap)
]

start = {bpm: 120 playing: false taps: 0}
app({title: "Tempo" width: 360 height: 640} start step view)
```

That file is the whole app: [`template/app.ry`](template/app.ry).

## From a phone, without a computer

1. Create a repository on github.com and add the files of
   [`template/`](template) to it (`app.ry` and `.github/workflows/app.yml`
   are enough).
2. While the repository of Rythme is private, add a `REPOS_TOKEN` secret to
   your repository (Settings, Secrets and variables, Actions): a GitHub token
   that can read `maxlestage/Rythme`.
3. Edit `app.ry` in the browser and commit.
4. The **Actions** tab checks it, tests it, builds the APK on Linux and the
   IPA on one of GitHub's Macs, then puts both in the **Releases**. On
   Android, open the release and tap the `.apk`. On an iPhone, see below.

The APK and the IPA of the template itself are in the
[Releases of this repository](https://github.com/maxlestage/rythme-mobile/releases).

## With a computer

```sh
cargo install --locked --git https://github.com/maxlestage/rythme-mobile rymo
rymo new my_app && cd my_app
rymo run              # the app in a window
rymo check            # the mistakes, with their help
rymo test             # the tests (`test "..."` in the .ry files)
rymo doctor           # what is missing to build for Android and iOS
rymo build android    # dist/my_app.apk
rymo build ios        # dist/my_app.ipa (on a Mac; --simulator for Xcode's simulator)
```

`rymo build android` needs [cargo-apk2](https://crates.io/crates/cargo-apk2),
the Rust target `aarch64-linux-android`, the Android SDK and NDK, and a JDK
for `keytool`. `rymo build ios` needs a Mac with Xcode and the Rust target
`aarch64-apple-ios`. `rymo doctor` says what is missing.

An icon? Put `icon.png` (square, 1024 × 1024) beside `app.ry`; without it,
Rythme draws one with the first letter of the app's name.

## How it works

- An app is an ordinary Rythme program: `app` for widget apps (labels,
  buttons, text fields, checkboxes, lists, rows, columns), `play` for 2D
  drawings and games. The same file runs in a window on a computer.
- [`crates/rymo`](crates/rymo) is the command line tool, in Rust.
- [`crates/rymo-android`](crates/rymo-android) is the Android engine, in Rust,
  on Android's `NativeActivity`. [`crates/rymo-ios`](crates/rymo-ios) is the
  iOS engine, in Rust, on UIKit through the crates objc2. Both share
  [`crates/rymo-engine`](crates/rymo-engine): the interpreter of Rythme runs
  the app, Rythme draws every pixel itself, the engine shows the frames full
  screen (out of the notch on an iPhone). A touch is a click; two fingers show
  the keyboard; Android's back button closes the app.
- [`site/`](site) is the presentation site, written in Rythme with
  [Facile](https://github.com/maxlestage/Facile): three languages, a PWA.

| Part | Language | Versions |
|---|---|---|
| Apps | Rythme | Rythme 1.2 |
| Tool and engines | Rust (edition 2024) | Rust stable, android-activity 0.6.1, ndk 0.9.0, cargo-apk2 1.5.0, objc2 0.6.5, objc2-ui-kit 0.3.2 |
| Android | NDK 30, SDK 37 | min SDK 26 (Android 8) |
| iOS | Xcode 26 (GitHub's macos-26 runners) | iOS 16 or later |
| Site | Rythme + Facile | Facile 0.2.0 |

## On an iPhone

Apple installs only signed apps. Three ways, all without a Mac of your own:

- **TestFlight** (an Apple Developer account), with one App Store Connect API
  key and nothing else: in App Store Connect, *Users and Access*,
  *Integrations*, *App Store Connect API*, make a team key with the **Admin**
  access; give its id, its issuer id and the text of its `.p8` as the secrets
  `APP_STORE_CONNECT_KEY_ID`, `APP_STORE_CONNECT_ISSUER_ID` and
  `APP_STORE_CONNECT_KEY`, and the bundle id as the variable `APP_ID`. The
  workflow registers the bundle id, has Apple make the certificate and the
  profile (kept encrypted in the branch `ios-signing`), signs the app and
  sends it to TestFlight. Once only, make the app in App Store Connect
  (*Apps*, *+*, *New App*, with that bundle id): the API cannot.
- **SideStore** or **AltStore** (a free Apple ID): they install the `.ipa` of
  the Releases and sign it with your Apple ID (again every 7 days).
- In the **simulator** of Xcode, on a Mac: `rymo build ios --simulator`.

## Links

[Rythme](https://github.com/maxlestage/Rythme) ·
[Facile](https://github.com/maxlestage/Facile) ·
[RYFORGE](https://github.com/maxlestage/RYFORGE) ·
[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [MIT License](LICENSE)
