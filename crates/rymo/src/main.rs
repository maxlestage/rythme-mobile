//! `rymo`: mobile apps written in Rythme.
//!
//! An app is a folder with `app.ry`, an ordinary Rythme program that calls
//! `app` (buttons, labels, text fields) or `play` (2D drawings and games).
//! There is nothing else to write: no configuration file, no other language.
//!
//! ```text
//! rymo new tempo          a new app, ready to build (and its GitHub workflow)
//! rymo check              finds the mistakes, without running anything
//! rymo test               runs the tests (`test "..."` in the .ry files)
//! rymo run                opens the app in a window, on a computer
//! rymo build android      makes dist/<app>.apk, for an Android phone
//! rymo build ios          makes dist/<app>.ipa, for an iPhone (on a Mac)
//! rymo doctor             says what is missing to build for Android and iOS
//! ```

mod android;
mod apple;
mod icon;
mod ios;
mod project;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "rymo: mobile apps written in Rythme

Usage:
  rymo new <name>              creates the folder <name> with app.ry, ready to build
  rymo check [folder]          finds the mistakes of the app, without running it
  rymo test [folder]           runs the tests of the app
  rymo run [folder]            opens the app in a window (on a computer)
  rymo build android [folder]  makes dist/<app>.apk, for an Android phone
  rymo build ios [folder]      makes dist/<app>.ipa, for an iPhone (on a Mac);
                               --simulator: dist/<app>-simulator.zip, for Xcode's simulator
  rymo ios signing [--store d]  with an App Store Connect API key: the certificate and the
                               profile for TestFlight, made by Apple, kept encrypted in d
  rymo ios upload [folder]     sends dist/<app>.ipa to App Store Connect, for TestFlight
  rymo doctor [android|ios]    says what is missing to build for Android and iOS
  rymo version                 the versions of rymo and Rythme

The folder is the current one when it is not given.
Without a computer: put app.ry in a GitHub repository with the workflow that
`rymo new` writes; each push builds the APK and the IPA and puts them in the
Releases (the iPhone app is built on GitHub's Macs).";

/// Deep recursion needs a big stack, as in the `rythme` program.
const STACK_SIZE: usize = 1 << 30;

fn main() -> ExitCode {
    rythme::lang::set(rythme::lang::detect());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let folder = |rest: &[&str]| PathBuf::from(rest.first().copied().unwrap_or("."));
    let result = match words.as_slice() {
        [] | ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            Ok(())
        }
        ["version" | "--version" | "-V"] => {
            println!("rymo {} (Rythme {})", env!("CARGO_PKG_VERSION"), rythme_version());
            Ok(())
        }
        ["new", name] => project::new(Path::new(name)),
        ["check", rest @ ..] if rest.len() <= 1 => check(&folder(rest)),
        ["test", rest @ ..] if rest.len() <= 1 => test(&folder(rest)),
        ["run", rest @ ..] if rest.len() <= 1 => run(&folder(rest)),
        ["build", "android", rest @ ..] if rest.len() <= 1 => {
            let dir = folder(rest);
            check(&dir).and_then(|()| android::build(&dir))
        }
        ["build", "ios", rest @ ..] => {
            let simulator = rest.contains(&"--simulator");
            let rest: Vec<&str> = rest.iter().copied().filter(|w| *w != "--simulator").collect();
            if rest.len() > 1 {
                Err(format!("rymo build ios [--simulator] [folder], not: {}", rest.join(" ")))
            } else {
                let dir = folder(&rest);
                check(&dir).and_then(|()| ios::build(&dir, simulator))
            }
        }
        ["ios", "signing", rest @ ..] => {
            let (store, rest) = match rest {
                ["--store", store, rest @ ..] => (PathBuf::from(store), rest),
                rest => (PathBuf::from(".rymo/ios-signing"), rest),
            };
            if rest.len() > 1 {
                Err(format!("rymo ios signing [--store folder] [folder], not: {}", rest.join(" ")))
            } else {
                apple::signing(&folder(rest), &store)
            }
        }
        ["ios", "upload", rest @ ..] if rest.len() <= 1 => apple::upload(&folder(rest)),
        ["build", ..] => Err("build what? `rymo build android` or `rymo build ios`".into()),
        ["doctor"] => android::doctor(None),
        ["doctor", which @ ("android" | "ios")] => android::doctor(Some(which)),
        _ => Err(format!("unknown command: rymo {}\n\n{HELP}", words.join(" "))),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            if !message.is_empty() {
                eprintln!("rymo: {message}");
            }
            ExitCode::FAILURE
        }
    }
}

fn rythme_version() -> &'static str {
    option_env!("RYMO_RYTHME_VERSION").unwrap_or("1.2")
}

/// The `app.ry` of a folder, or why there is none.
pub fn app_file(dir: &Path) -> Result<PathBuf, String> {
    let file = dir.join("app.ry");
    if file.is_file() {
        Ok(file)
    } else {
        Err(format!("no app.ry in {}: an app starts with app.ry (rymo new <name> makes one)", shown(dir)))
    }
}

pub fn shown(dir: &Path) -> String {
    if dir == Path::new(".") { "this folder".into() } else { dir.display().to_string() }
}

/// Parses and checks `app.ry` and the files it uses, reporting each mistake.
fn check(dir: &Path) -> Result<(), String> {
    let file = app_file(dir)?;
    let mut driver = rythme::driver::Driver::new();
    match driver.load_file(&file) {
        Some(_) => {
            println!("✓ {} has no mistakes", file.display());
            Ok(())
        }
        // The mistakes are already reported, with their help.
        None => Err(String::new()),
    }
}

fn test(dir: &Path) -> Result<(), String> {
    app_file(dir)?;
    let options = rythme::testing::Options::default();
    match rythme::testing::run_paths(&[dir.to_path_buf()], &options) {
        Ok(summary) if summary.ok() => Ok(()),
        Ok(_) => Err(String::new()),
        Err(diagnostic) => Err(diagnostic.message.clone()),
    }
}

/// Runs the app as `rythme app.ry` does: the window on the main thread, the
/// program on a thread with a big stack.
fn run(dir: &Path) -> Result<(), String> {
    let file = app_file(dir)?;
    let main = rythme::window::claim_main_thread();
    let finished = main.finished();
    let child = std::thread::Builder::new()
        .name("rythme".into())
        .stack_size(STACK_SIZE)
        .spawn(move || {
            let _finished = finished;
            let mut driver = rythme::driver::Driver::new();
            let Some(module) = driver.load_file(&file) else { return 1 };
            match driver.execute(&module, rythme::interp::Mode::Run) {
                Ok(_) => 0,
                Err(_) => 1,
            }
        })
        .map_err(|e| e.to_string())?;
    match main.serve(child) {
        0 => Ok(()),
        _ => Err(String::new()),
    }
}
