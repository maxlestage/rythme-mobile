# Rythme Mobile

**Mobile apps in a single Rythme file.** The tool and the Android engine are
written in Rust: no Java, no Kotlin, no JavaScript, no configuration file.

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
   [`template/`](template) to it (`app.ry` and `.github/workflows/android.yml`
   are enough).
2. While the repository of Rythme is private, add a `REPOS_TOKEN` secret to
   your repository (Settings, Secrets and variables, Actions): a GitHub token
   that can read `maxlestage/Rythme`.
3. Edit `app.ry` in the browser and commit.
4. The **Actions** tab checks it, tests it and builds the APK, then puts it
   in the **Releases**. Open the release on the phone and tap the `.apk`.

The APK of the template itself is in the
[Releases of this repository](https://github.com/maxlestage/rythme-mobile/releases).

## With a computer

```sh
cargo install --locked --git https://github.com/maxlestage/rythme-mobile rymo
rymo new my_app && cd my_app
rymo run              # the app in a window
rymo check            # the mistakes, with their help
rymo test             # the tests (`test "..."` in the .ry files)
rymo doctor           # what is missing to build for Android
rymo build android    # dist/my_app.apk
```

`rymo build android` needs [cargo-apk2](https://crates.io/crates/cargo-apk2),
the Rust target `aarch64-linux-android`, the Android SDK and NDK, and a JDK
for `keytool`; `rymo doctor` says what is missing.

## How it works

- An app is an ordinary Rythme program: `app` for widget apps (labels,
  buttons, text fields, checkboxes, lists, rows, columns), `play` for 2D
  drawings and games. The same file runs in a window on a computer.
- [`crates/rymo`](crates/rymo) is the command line tool, in Rust.
- [`crates/rymo-android`](crates/rymo-android) is the Android engine, in Rust,
  on Android's `NativeActivity`: the interpreter of Rythme runs the app,
  Rythme draws every pixel itself, the engine shows the frames full screen.
  A touch is a click; two fingers show the keyboard; the back button closes
  the app.
- [`site/`](site) is the presentation site, written in Rythme with
  [Facile](https://github.com/maxlestage/Facile): three languages, a PWA.

| Part | Language | Versions |
|---|---|---|
| Apps | Rythme | Rythme 1.2 |
| Tool and engine | Rust (edition 2024) | Rust stable, android-activity 0.6.1, ndk 0.9.0, cargo-apk2 1.5.0 |
| Android | NDK 30, SDK 37 | min SDK 26 (Android 8) |
| Site | Rythme + Facile | Facile 0.2.0 |

## And the iPhone?

Not yet: see the [roadmap](ROADMAP.md). The site installs on an iPhone as a PWA.

## Links

[Rythme](https://github.com/maxlestage/Rythme) ·
[Facile](https://github.com/maxlestage/Facile) ·
[RYFORGE](https://github.com/maxlestage/RYFORGE) ·
[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [MIT License](LICENSE)
