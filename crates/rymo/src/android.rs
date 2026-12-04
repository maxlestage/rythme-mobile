//! `rymo build android` and `rymo doctor`.
//!
//! The APK is made by cargo-apk2 from a small Rust project that rymo writes
//! in `.rymo/android` (never to edit: it is written again at each build):
//! the engine (the crate rymo-android) and the `.ry` files of the app,
//! which the engine takes from `RYMO_APP_DIR`. The APK is copied to `dist/`.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::app_file;
use crate::project::{Info, info};

/// The phones built for: every phone of the last ten years is 64-bit ARM.
/// `RYMO_TARGETS` gives others (`x86_64-linux-android` for an emulator).
const TARGETS: &str = "aarch64-linux-android";

/// Where an engine (`rymo-android`, `rymo-ios`) comes from: `RYMO_ENGINE`
/// (the folder of a copy of the repository of Rythme Mobile, to work on it),
/// else the repository on GitHub.
pub fn engine(name: &str) -> String {
    match std::env::var("RYMO_ENGINE") {
        Ok(path) if !path.is_empty() => {
            let path = std::fs::canonicalize(&path).unwrap_or_else(|_| PathBuf::from(&path)).join("crates").join(name);
            format!("{{ path = {:?} }}", path.display().to_string())
        }
        _ => "{ git = \"https://github.com/maxlestage/rythme-mobile\", branch = \"master\" }".into(),
    }
}

/// The `Cargo.toml` of the Android project of an app.
pub fn manifest(app: &Info, targets: &[String], keystore: Option<&Path>) -> String {
    let targets = targets.iter().map(|t| format!("{t:?}")).collect::<Vec<_>>().join(", ");
    let signing = keystore
        .map(|k| {
            format!("\n[package.metadata.android.signing.release]\npath = {:?}\nkeystore_password = \"android\"\n", k.display().to_string())
        })
        .unwrap_or_default();
    format!(
        r#"# Written by rymo at each build: change app.ry, not this file.
[package]
name = "{slug}"
version = "{version}"
edition = "2024"
publish = false

[lib]
crate-type = ["cdylib"]
path = "lib.rs"

[dependencies]
rymo-android = {engine}

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true

[workspace]

[package.metadata.android]
package = "{id}"
apk_name = "{slug}"
build_targets = [{targets}]
strip = "strip"
resources = "res"

[package.metadata.android.sdk]
min_sdk_version = 26
target_sdk_version = 37

[package.metadata.android.application]
label = {name:?}
icon = "@mipmap/ic_launcher"
theme = "@android:style/Theme.DeviceDefault.NoActionBar.Fullscreen"

[[package.metadata.android.application.activity]]
name = "android.app.NativeActivity"
config_changes = "orientation|keyboardHidden|keyboard|screenSize|screenLayout|uiMode|density"
launch_mode = "singleTask"
orientation = "portrait"
window_soft_input_mode = "adjustResize"
exported = true

[[package.metadata.android.application.activity.meta_data]]
name = "android.app.lib_name"
value = "{slug}"

[[package.metadata.android.application.activity.intent_filter]]
actions = ["android.intent.action.MAIN"]
categories = ["android.intent.category.LAUNCHER"]
{signing}"#,
        slug = app.slug,
        id = app.id,
        name = app.name,
        version = env!("CARGO_PKG_VERSION"),
        engine = engine("rymo-android"),
    )
}

/// The library of the Android project: Android calls `android_main`, the engine does the rest.
pub const LIB: &str = "// Written by rymo at each build: change app.ry, not this file.
#[unsafe(no_mangle)]
fn android_main(app: rymo_android::AndroidApp) {
    rymo_android::main(app)
}
";

pub fn build(dir: &Path) -> Result<(), String> {
    let file = app_file(dir)?;
    let dir = std::fs::canonicalize(dir).map_err(|e| e.to_string())?;
    let source = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let folder = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let app = info(&source, &folder);
    let targets: Vec<String> = std::env::var("RYMO_TARGETS")
        .unwrap_or_else(|_| TARGETS.into())
        .split([',', ' '])
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect();

    let missing = problems();
    if !missing.is_empty() {
        return Err(format!("the APK cannot be built here yet:\n{}\n(rymo doctor says the same)", list(&missing)));
    }
    let keystore = if std::env::var_os("CARGO_APK_RELEASE_KEYSTORE").is_some() { None } else { Some(debug_keystore()?) };

    let project = dir.join(".rymo").join("android");
    std::fs::create_dir_all(&project).map_err(|e| e.to_string())?;
    std::fs::write(project.join("Cargo.toml"), manifest(&app, &targets, keystore.as_deref())).map_err(|e| e.to_string())?;
    std::fs::write(project.join("lib.rs"), LIB).map_err(|e| e.to_string())?;
    // The icon: icon.png of the app as it is (Android scales it), or the one Rythme draws.
    let mipmap = project.join("res").join("mipmap-xxxhdpi");
    std::fs::create_dir_all(&mipmap).map_err(|e| e.to_string())?;
    let icon = match crate::icon::given(&dir) {
        Some(path) => std::fs::read(path).map_err(|e| e.to_string())?,
        None => crate::icon::drawn(&app.name, 192),
    };
    std::fs::write(mipmap.join("ic_launcher.png"), icon).map_err(|e| e.to_string())?;

    println!("Building {} ({}) for {}…", app.name, app.id, targets.join(", "));
    let mut cargo = Command::new("cargo");
    cargo.args(["apk2", "build", "--release", "--lib"]).current_dir(&project).env("RYMO_APP_DIR", &dir);
    for t in &targets {
        cargo.args(["--target", t]);
    }
    if let Some(ndk) = ndk() {
        cargo.env("ANDROID_NDK_ROOT", ndk);
    }
    if let Some(sdk) = sdk() {
        cargo.env("ANDROID_HOME", sdk);
    }
    let status = cargo.status().map_err(|e| format!("cargo could not start: {e}"))?;
    if !status.success() {
        return Err("the build of the APK failed (its errors are above)".into());
    }
    let apk = project.join("target").join("release").join("apk").join(format!("{}.apk", app.slug));
    if !apk.is_file() {
        return Err(format!("the APK is not where cargo-apk2 puts it: {}", apk.display()));
    }
    let dist = dir.join("dist");
    std::fs::create_dir_all(&dist).map_err(|e| e.to_string())?;
    let out = dist.join(format!("{}.apk", app.slug));
    std::fs::copy(&apk, &out).map_err(|e| e.to_string())?;
    let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
    println!("✓ {} ({:.1} MB): open it on an Android phone to install the app", out.display(), size as f64 / 1e6);
    Ok(())
}

/// Says what is there and what is missing to build for Android and iOS (or
/// only `which` of them). Fails when nothing asked can be built.
pub fn doctor(which: Option<&str>) -> Result<(), String> {
    let found = |what: &str, path: Option<String>| match path {
        Some(p) => println!("  ✓ {what}: {p}"),
        None => println!("  ✗ {what}"),
    };
    println!("rymo {}", env!("CARGO_PKG_VERSION"));
    found("cargo", output("cargo", &["--version"]));
    found("cargo-apk2", output("cargo", &["apk2", "--version"]).or_else(|| output("cargo-apk2", &["--version"])));
    found("Android SDK", sdk().map(|p| p.display().to_string()));
    found("Android NDK", ndk().map(|p| p.display().to_string()));
    found("keytool (Java)", output("keytool", &["-help"]).map(|_| "found".to_string()));
    let missing = problems();
    if missing.is_empty() {
        println!("\nAndroid: everything is there: rymo build android");
    } else {
        println!("\nAndroid: missing\n{}", list(&missing));
    }
    let ios = crate::ios::problems("aarch64-apple-ios");
    if ios.is_empty() {
        found("Xcode", output("xcodebuild", &["-version"]));
        println!("\niOS: everything is there: rymo build ios");
    } else {
        println!("\niOS: missing\n{}", list(&ios));
    }
    let ready = match which {
        Some("android") => missing.is_empty(),
        Some("ios") => ios.is_empty(),
        _ => missing.is_empty() || ios.is_empty(),
    };
    if ready {
        Ok(())
    } else {
        println!("\nNo computer? Build on GitHub: the workflow of `rymo new` does all this for you.");
        Err(String::new())
    }
}

pub fn list(items: &[String]) -> String {
    items.iter().map(|i| format!("  - {i}")).collect::<Vec<_>>().join("\n")
}

/// What is missing to build an APK, each with how to get it.
fn problems() -> Vec<String> {
    let mut missing = Vec::new();
    if output("cargo", &["apk2", "--version"]).is_none() {
        missing.push("cargo-apk2: cargo install cargo-apk2 --locked".into());
    }
    let installed = output("rustup", &["target", "list", "--installed"]).unwrap_or_default();
    let targets = std::env::var("RYMO_TARGETS").unwrap_or_else(|_| TARGETS.into());
    for t in targets.split([',', ' ']).filter(|t| !t.is_empty()) {
        if !installed.lines().any(|l| l.trim() == t) && output("rustup", &["--version"]).is_some() {
            missing.push(format!("the Rust target {t}: rustup target add {t}"));
        }
    }
    if sdk().is_none() {
        missing.push("the Android SDK: set ANDROID_HOME to its folder".into());
    }
    if ndk().is_none() {
        missing.push("the Android NDK: sdkmanager \"ndk;30.0.16248370\", or set ANDROID_NDK_ROOT".into());
    }
    if output("keytool", &["-help"]).is_none() && std::env::var_os("CARGO_APK_RELEASE_KEYSTORE").is_none() {
        missing.push("keytool, to sign the APK: install a Java JDK".into());
    }
    missing
}

/// The first line a command writes, if it runs and succeeds.
pub fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let text = if text.trim().is_empty() { String::from_utf8_lossy(&out.stderr).to_string() } else { text };
    Some(if args == ["target", "list", "--installed"] { text } else { text.lines().next().unwrap_or("").trim().to_string() })
}

fn existing(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_dir())
}

fn sdk() -> Option<PathBuf> {
    existing("ANDROID_HOME").or_else(|| existing("ANDROID_SDK_ROOT"))
}

/// The NDK: named by a variable (GitHub's runners have ANDROID_NDK_LATEST_HOME),
/// or the newest one in the SDK.
fn ndk() -> Option<PathBuf> {
    ["ANDROID_NDK_ROOT", "ANDROID_NDK_HOME", "ANDROID_NDK_LATEST_HOME", "NDK_HOME"].iter().find_map(|v| existing(v)).or_else(|| {
        let mut versions: Vec<PathBuf> = std::fs::read_dir(sdk()?.join("ndk")).ok()?.flatten().map(|e| e.path()).collect();
        versions.sort_by_key(|p| version_key(p));
        versions.pop()
    })
}

fn version_key(path: &Path) -> Vec<u64> {
    path.file_name().map(|n| n.to_string_lossy().split('.').map(|p| p.parse().unwrap_or(0)).collect()).unwrap_or_default()
}

/// The key that signs the APK, made once: an APK installs only signed. For
/// a store, give your own with CARGO_APK_RELEASE_KEYSTORE and
/// CARGO_APK_RELEASE_KEYSTORE_PASSWORD.
fn debug_keystore() -> Result<PathBuf, String> {
    let home = std::env::var_os("ANDROID_USER_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".android")));
    let home = home.ok_or("no home folder for the key that signs the APK")?;
    let path = home.join("debug.keystore");
    if path.is_file() {
        return Ok(path);
    }
    std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    let status = Command::new("keytool")
        .args(["-genkeypair", "-keystore"])
        .arg(&path)
        .args(["-storepass", "android", "-alias", "androiddebugkey", "-keypass", "android"])
        .args(["-dname", "CN=Rythme Mobile,O=Rythme,C=FR", "-keyalg", "RSA", "-keysize", "2048", "-validity", "10000"])
        .stdout(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("keytool could not start: {e}"))?;
    if status.success() { Ok(path) } else { Err("keytool could not make the key that signs the APK".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_android_project_is_a_native_activity() {
        let app = Info { name: "Tempo".into(), slug: "tempo".into(), id: "app.rythme.tempo".into() };
        let m = manifest(&app, &["aarch64-linux-android".into()], Some(Path::new("/k/debug.keystore")));
        assert!(m.contains("package = \"app.rythme.tempo\""));
        assert!(m.contains("name = \"android.app.NativeActivity\""));
        assert!(m.contains("value = \"tempo\""), "the library Android loads");
        assert!(m.contains("label = \"Tempo\""));
        assert!(m.contains("icon = \"@mipmap/ic_launcher\""));
        assert!(m.contains("build_targets = [\"aarch64-linux-android\"]"));
        assert!(m.contains("path = \"/k/debug.keystore\""));
        assert!(m.contains("[workspace]"), "never part of another project");
        assert!(LIB.contains("android_main"));
    }

    #[test]
    fn the_newest_ndk_wins() {
        let mut v = [PathBuf::from("ndk/27.2.12479018"), PathBuf::from("ndk/30.0.16248370"), PathBuf::from("ndk/29.0.14206865")];
        v.sort_by_key(|p| version_key(p));
        assert_eq!(v.last().unwrap(), &PathBuf::from("ndk/30.0.16248370"));
    }
}
