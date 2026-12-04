//! `rymo build ios`: an iPhone app, made on a Mac (GitHub's macOS runners
//! are Macs: the workflow of `rymo new` builds it there, from a phone).
//!
//! rymo writes a small Rust project in `.rymo/ios` (the engine, rymo-ios,
//! and the `.ry` files of the app, which the engine takes from
//! `RYMO_APP_DIR`), builds it with cargo, and puts the program in an app
//! bundle with its `Info.plist` and its icon: no Xcode project, no Swift.
//!
//! - `rymo build ios` makes `dist/<app>.ipa`, for an iPhone. Signed for the
//!   App Store and TestFlight when `RYMO_IOS_IDENTITY` (a signing identity
//!   in the keychain) and `RYMO_IOS_PROFILE` (its provisioning profile) are
//!   given; otherwise signed ad hoc, for the tools that sign it again with
//!   an Apple ID of their own (SideStore, AltStore).
//! - `rymo build ios --simulator` makes `dist/<app>-simulator.zip`, the app
//!   for Xcode's simulator.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::android::{engine, output};
use crate::app_file;
use crate::project::{Info, info};

/// The oldest iOS the apps run on.
pub const MINIMUM_IOS: &str = "16.0";

/// What an app needs to know about the Xcode that builds it, for the App
/// Store (`DTXcode`, `DTSDKName`...): read from `xcrun` and `xcodebuild`.
#[derive(Debug, Default, PartialEq)]
pub struct Sdk {
    pub platform_version: String,
    pub sdk_build: String,
    pub xcode: String,
    pub xcode_build: String,
}

/// The `Cargo.toml` of the iOS project of an app.
pub fn manifest(app: &Info) -> String {
    format!(
        r#"# Written by rymo at each build: change app.ry, not this file.
[package]
name = "{slug}"
version = "{version}"
edition = "2024"
publish = false

[[bin]]
name = "{slug}"
path = "main.rs"

[dependencies]
rymo-ios = {engine}

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true

[workspace]
"#,
        slug = app.slug,
        version = env!("CARGO_PKG_VERSION"),
        engine = engine("rymo-ios"),
    )
}

/// The program of the iOS project: the engine does everything.
pub const MAIN: &str = "// Written by rymo at each build: change app.ry, not this file.
fn main() {
    rymo_ios::main()
}
";

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The `Info.plist` of the app: its name, its id, full screen, portrait.
pub fn info_plist(app: &Info, simulator: bool, version: &str, build: &str, icon: bool, sdk: &Sdk) -> String {
    let platform = if simulator { "iphonesimulator" } else { "iphoneos" };
    let mut keys = vec![
        ("CFBundleDevelopmentRegion", "<string>en</string>".to_string()),
        ("CFBundleDisplayName", format!("<string>{}</string>", escape(&app.name))),
        ("CFBundleName", format!("<string>{}</string>", escape(&app.name))),
        ("CFBundleExecutable", format!("<string>{}</string>", app.slug)),
        ("CFBundleIdentifier", format!("<string>{}</string>", escape(&app.id))),
        ("CFBundleInfoDictionaryVersion", "<string>6.0</string>".into()),
        ("CFBundlePackageType", "<string>APPL</string>".into()),
        ("CFBundleShortVersionString", format!("<string>{}</string>", escape(version))),
        ("CFBundleVersion", format!("<string>{}</string>", escape(build))),
        (
            "CFBundleSupportedPlatforms",
            format!("<array><string>{}</string></array>", if simulator { "iPhoneSimulator" } else { "iPhoneOS" }),
        ),
        ("DTPlatformName", format!("<string>{platform}</string>")),
        ("LSRequiresIPhoneOS", "<true/>".into()),
        ("MinimumOSVersion", format!("<string>{MINIMUM_IOS}</string>")),
        ("UIDeviceFamily", "<array><integer>1</integer></array>".into()),
        ("UIRequiredDeviceCapabilities", "<array><string>arm64</string></array>".into()),
        ("UILaunchScreen", "<dict/>".into()),
        ("UIRequiresFullScreen", "<true/>".into()),
        ("UIStatusBarHidden", "<true/>".into()),
        ("UIViewControllerBasedStatusBarAppearance", "<false/>".into()),
        ("UISupportedInterfaceOrientations", "<array><string>UIInterfaceOrientationPortrait</string></array>".into()),
        ("ITSAppUsesNonExemptEncryption", "<false/>".into()),
    ];
    if icon {
        keys.push(("CFBundleIconName", "<string>AppIcon</string>".into()));
        keys.push((
            "CFBundleIcons",
            "<dict><key>CFBundlePrimaryIcon</key><dict><key>CFBundleIconName</key><string>AppIcon</string></dict></dict>".into(),
        ));
    }
    if !sdk.platform_version.is_empty() {
        keys.push(("DTCompiler", "<string>com.apple.compilers.llvm.clang.1_0</string>".into()));
        keys.push(("DTPlatformVersion", format!("<string>{}</string>", sdk.platform_version)));
        keys.push(("DTSDKName", format!("<string>{platform}{}</string>", sdk.platform_version)));
        keys.push(("DTPlatformBuild", format!("<string>{}</string>", sdk.sdk_build)));
        keys.push(("DTSDKBuild", format!("<string>{}</string>", sdk.sdk_build)));
        keys.push(("DTXcode", format!("<string>{}</string>", sdk.xcode)));
        keys.push(("DTXcodeBuild", format!("<string>{}</string>", sdk.xcode_build)));
    }
    let body: String = keys.iter().map(|(k, v)| format!("\t<key>{k}</key>\n\t{v}\n")).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n{body}</dict>\n</plist>\n"
    )
}

/// `Xcode 26.6\nBuild version 17F42` → (`2660`, `17F42`), as Xcode writes them in its apps.
pub fn xcode_version(text: &str) -> (String, String) {
    let mut lines = text.lines();
    let version = lines.next().and_then(|l| l.strip_prefix("Xcode ")).unwrap_or("").trim();
    let build = lines.next().and_then(|l| l.strip_prefix("Build version ")).unwrap_or("").trim();
    let mut parts: Vec<u32> = version.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    parts.resize(3, 0);
    let number = if version.is_empty() { String::new() } else { format!("{}{}{}", parts[0], parts[1].min(9), parts[2].min(9)) };
    (format!("{number:0>4}"), build.to_string())
}

/// The asset catalog of the icon: one picture of 1024 × 1024, which Xcode
/// makes every size from.
pub const ICON_CONTENTS: &str = r#"{
  "images" : [
    { "filename" : "icon.png", "idiom" : "universal", "platform" : "ios", "size" : "1024x1024" }
  ],
  "info" : { "author" : "rymo", "version" : 1 }
}
"#;

fn sdk(platform: &str) -> Sdk {
    let (xcode, xcode_build) = xcode_version(&full_output("xcodebuild", &["-version"]).unwrap_or_default());
    Sdk {
        platform_version: output("xcrun", &["--sdk", platform, "--show-sdk-version"]).unwrap_or_default(),
        sdk_build: output("xcrun", &["--sdk", platform, "--show-sdk-build-version"]).unwrap_or_default(),
        xcode,
        xcode_build,
    }
}

fn full_output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
}

fn run(command: &mut Command, what: &str) -> Result<(), String> {
    let status = command.status().map_err(|e| format!("{what} could not start: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{what} failed (its errors are above)")) }
}

/// What is missing to build for iOS, each with how to get it.
pub fn problems(target: &str) -> Vec<String> {
    let mut missing = Vec::new();
    if !cfg!(target_os = "macos") {
        missing.push("a Mac: Apple's tools build iPhone apps only on macOS (the workflow of `rymo new` builds on GitHub's Macs)".into());
        return missing;
    }
    if output("xcodebuild", &["-version"]).is_none() {
        missing.push("Xcode: install it from the App Store, then run it once".into());
    }
    let installed = output("rustup", &["target", "list", "--installed"]).unwrap_or_default();
    if output("rustup", &["--version"]).is_some() && !installed.lines().any(|l| l.trim() == target) {
        missing.push(format!("the Rust target {target}: rustup target add {target}"));
    }
    missing
}

pub fn build(dir: &Path, simulator: bool) -> Result<(), String> {
    let file = app_file(dir)?;
    let target = if simulator { "aarch64-apple-ios-sim" } else { "aarch64-apple-ios" };
    let missing = problems(target);
    if !missing.is_empty() {
        return Err(format!("the iOS app cannot be built here:\n{}", crate::android::list(&missing)));
    }
    let dir = std::fs::canonicalize(dir).map_err(|e| e.to_string())?;
    let source = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let folder = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let app = info(&source, &folder);
    let platform = if simulator { "iphonesimulator" } else { "iphoneos" };
    let project = dir.join(".rymo").join("ios");
    let write = |path: PathBuf, content: &[u8]| -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))
    };
    write(project.join("Cargo.toml"), manifest(&app).as_bytes())?;
    write(project.join("main.rs"), MAIN.as_bytes())?;

    println!("Building {} ({}) for {}…", app.name, app.id, if simulator { "the simulator" } else { "the iPhone" });
    run(
        Command::new("cargo")
            .args(["build", "--release", "--target", target])
            .current_dir(&project)
            .env("RYMO_APP_DIR", &dir)
            .env("IPHONEOS_DEPLOYMENT_TARGET", MINIMUM_IOS),
        "cargo",
    )?;

    // The bundle: the program, Info.plist, PkgInfo, the icon.
    let bundle = project.join(format!("{}.app", app.slug));
    let _ = std::fs::remove_dir_all(&bundle);
    std::fs::create_dir_all(&bundle).map_err(|e| e.to_string())?;
    let program = project.join("target").join(target).join("release").join(&app.slug);
    std::fs::copy(&program, bundle.join(&app.slug)).map_err(|e| format!("{}: {e}", program.display()))?;
    write(bundle.join("PkgInfo"), b"APPL????")?;

    let assets = project.join("Assets.xcassets");
    let _ = std::fs::remove_dir_all(&assets);
    let icon_set = assets.join("AppIcon.appiconset");
    write(assets.join("Contents.json"), b"{ \"info\" : { \"author\" : \"rymo\", \"version\" : 1 } }\n")?;
    write(icon_set.join("Contents.json"), ICON_CONTENTS.as_bytes())?;
    let icon = icon_set.join("icon.png");
    match crate::icon::given(&dir) {
        // sips (macOS) makes it 1024 × 1024, as the App Store wants it.
        Some(given) => run(
            Command::new("sips").args(["-z", "1024", "1024"]).arg(&given).arg("--out").arg(&icon).stdout(std::process::Stdio::null()),
            "sips",
        )?,
        None => write(icon.clone(), &crate::icon::drawn(&app.name, 1024))?,
    }
    let with_icon = Command::new("xcrun")
        .args(["actool", "--compile"])
        .arg(&bundle)
        .args(["--platform", platform, "--minimum-deployment-target", MINIMUM_IOS, "--app-icon", "AppIcon"])
        .args(["--target-device", "iphone", "--output-format", "human-readable-text"])
        .arg("--output-partial-info-plist")
        .arg(project.join("icon.plist"))
        .arg(&assets)
        .stdout(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !with_icon {
        eprintln!("rymo: the icon could not be compiled (xcrun actool): the app has none");
    }

    let version = std::env::var("RYMO_VERSION").unwrap_or_else(|_| "1.0".into());
    let number = std::env::var("RYMO_BUILD").unwrap_or_else(|_| "1".into());
    write(bundle.join("Info.plist"), info_plist(&app, simulator, &version, &number, with_icon, &sdk(platform)).as_bytes())?;
    if with_icon {
        // What actool says the icon needs, beside what rymo wrote (it keeps rymo's keys).
        let merge = format!("Merge {}", project.join("icon.plist").display());
        let _ = Command::new("/usr/libexec/PlistBuddy")
            .args(["-c", &merge])
            .arg(bundle.join("Info.plist"))
            .stdout(std::process::Stdio::null())
            .status();
    }

    sign(&bundle, &project, simulator)?;

    let dist = dir.join("dist");
    std::fs::create_dir_all(&dist).map_err(|e| e.to_string())?;
    let out = if simulator {
        let out = dist.join(format!("{}-simulator.zip", app.slug));
        let _ = std::fs::remove_file(&out);
        run(Command::new("ditto").args(["-c", "-k", "--keepParent"]).arg(&bundle).arg(&out), "ditto")?;
        out
    } else {
        // An .ipa is a zip of Payload/<app>.app.
        let payload = project.join("Payload");
        let _ = std::fs::remove_dir_all(&payload);
        std::fs::create_dir_all(&payload).map_err(|e| e.to_string())?;
        run(Command::new("ditto").arg(&bundle).arg(payload.join(bundle.file_name().unwrap())), "ditto")?;
        let out = dist.join(format!("{}.ipa", app.slug));
        let _ = std::fs::remove_file(&out);
        run(Command::new("ditto").args(["-c", "-k", "--sequesterRsrc", "--keepParent"]).arg(&payload).arg(&out), "ditto")?;
        out
    };
    let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
    println!("✓ {} ({:.1} MB)", out.display(), size as f64 / 1e6);
    if simulator {
        println!("  the app itself: {}", bundle.display());
    }
    Ok(())
}

/// Signs the bundle: with the identity and the profile given, or ad hoc.
fn sign(bundle: &Path, project: &Path, simulator: bool) -> Result<(), String> {
    let identity = std::env::var("RYMO_IOS_IDENTITY").ok().filter(|i| !i.is_empty() && !simulator);
    let Some(identity) = identity else {
        return run(Command::new("codesign").args(["--force", "--sign", "-", "--timestamp=none"]).arg(bundle), "codesign");
    };
    let profile =
        std::env::var("RYMO_IOS_PROFILE").map_err(|_| "RYMO_IOS_IDENTITY is set: RYMO_IOS_PROFILE must name the provisioning profile")?;
    std::fs::copy(&profile, bundle.join("embedded.mobileprovision")).map_err(|e| format!("{profile}: {e}"))?;
    // The entitlements of an App Store app: its id in its team, nothing else.
    let decoded = project.join("profile.plist");
    let plist = Command::new("security").args(["cms", "-D", "-i", &profile]).output().map_err(|e| e.to_string())?;
    if !plist.status.success() {
        return Err(format!("{profile} is not a provisioning profile"));
    }
    std::fs::write(&decoded, &plist.stdout).map_err(|e| e.to_string())?;
    let team = Command::new("plutil")
        .args(["-extract", "TeamIdentifier.0", "raw", "-o", "-"])
        .arg(&decoded)
        .output()
        .map_err(|e| e.to_string())?;
    let team = String::from_utf8_lossy(&team.stdout).trim().to_string();
    if team.is_empty() {
        return Err(format!("{profile} names no team"));
    }
    let bundle_id = Command::new("plutil")
        .args(["-extract", "CFBundleIdentifier", "raw", "-o", "-"])
        .arg(bundle.join("Info.plist"))
        .output()
        .map_err(|e| e.to_string())?;
    let entitlements = project.join("entitlements.plist");
    std::fs::write(&entitlements, entitlements_plist(&team, String::from_utf8_lossy(&bundle_id.stdout).trim()))
        .map_err(|e| e.to_string())?;
    run(Command::new("codesign").args(["--force", "--sign", &identity, "--entitlements"]).arg(&entitlements).arg(bundle), "codesign")
}

/// The entitlements of an app signed for the App Store and TestFlight.
pub fn entitlements_plist(team: &str, bundle_id: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>application-identifier</key>\n\t<string>{team}.{id}</string>\n\t<key>com.apple.developer.team-identifier</key>\n\t<string>{team}</string>\n\t<key>get-task-allow</key>\n\t<false/>\n\t<key>beta-reports-active</key>\n\t<true/>\n</dict>\n</plist>\n",
        id = escape(bundle_id)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tempo() -> Info {
        Info { name: "Tempo & co".into(), slug: "tempo".into(), id: "app.rythme.tempo".into() }
    }

    #[test]
    fn the_ios_project_is_a_program_with_the_engine() {
        let m = manifest(&tempo());
        assert!(m.contains("name = \"tempo\"\npath = \"main.rs\""));
        assert!(m.contains("rymo-ios = "));
        assert!(m.contains("[workspace]"));
        assert!(MAIN.contains("rymo_ios::main()"));
    }

    #[test]
    fn info_plist_says_who_the_app_is() {
        let sdk = Sdk { platform_version: "26.2".into(), sdk_build: "23C53".into(), xcode: "2620".into(), xcode_build: "17C52".into() };
        let p = info_plist(&tempo(), false, "1.2", "42", true, &sdk);
        assert!(p.starts_with("<?xml"));
        assert!(p.contains("<key>CFBundleIdentifier</key>\n\t<string>app.rythme.tempo</string>"));
        assert!(p.contains("<key>CFBundleExecutable</key>\n\t<string>tempo</string>"));
        assert!(p.contains("<string>Tempo &amp; co</string>"), "the name is escaped");
        assert!(p.contains("<key>CFBundleVersion</key>\n\t<string>42</string>"));
        assert!(p.contains("<string>iPhoneOS</string>"));
        assert!(p.contains("<key>UILaunchScreen</key>"), "full screen on every iPhone");
        assert!(p.contains("<key>CFBundleIconName</key>"));
        assert!(p.contains("<string>iphoneos26.2</string>"));
        let sim = info_plist(&tempo(), true, "1.0", "1", false, &Sdk::default());
        assert!(sim.contains("<string>iPhoneSimulator</string>"));
        assert!(!sim.contains("CFBundleIconName"));
        assert!(!sim.contains("DTXcode"));
        assert_eq!(p.matches("<key>").count(), p.matches("</key>").count());
    }

    #[test]
    fn the_entitlements_name_the_app_in_its_team() {
        let e = entitlements_plist("A1B2C3D4E5", "com.example.tempo");
        assert!(e.contains("<string>A1B2C3D4E5.com.example.tempo</string>"));
        assert!(e.contains("<key>get-task-allow</key>\n\t<false/>"));
    }

    #[test]
    fn the_version_of_xcode_as_apps_write_it() {
        assert_eq!(xcode_version("Xcode 26.6\nBuild version 17F42\n"), ("2660".into(), "17F42".into()));
        assert_eq!(xcode_version("Xcode 26.1.1\nBuild version 17B100"), ("2611".into(), "17B100".into()));
    }

    #[test]
    fn without_a_mac_rymo_says_so() {
        if !cfg!(target_os = "macos") {
            assert!(problems("aarch64-apple-ios")[0].contains("a Mac"));
        }
    }
}
