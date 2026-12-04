//! Puts the files of the app into the engine: every `.ry` file of the folder
//! named by `RYMO_APP_DIR` (the template of the repository when it is not
//! set), as `app_files.rs` in `OUT_DIR`. On the phone they are written in
//! the app's own folder, then `app.ry` runs, so that `use` finds the others.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo::rerun-if-env-changed=RYMO_APP_DIR");
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let dir = match std::env::var("RYMO_APP_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => manifest.join("../../template"),
    };
    let dir = dir.canonicalize().unwrap_or_else(|_| panic!("the folder of the app is not there: {}", dir.display()));
    let mut files = Vec::new();
    collect(&dir, &dir, &mut files);
    files.sort();
    assert!(files.iter().any(|(name, _)| name == "app.ry"), "no app.ry in {}: the app starts with app.ry", dir.display());
    let mut out = String::from("/// The `.ry` files of the app: (path in its folder, content).\npub static FILES: &[(&str, &str)] = &[\n");
    for (name, path) in &files {
        println!("cargo::rerun-if-changed={}", path.display());
        writeln!(out, "    ({name:?}, include_str!({:?})),", path.display().to_string()).unwrap();
    }
    out.push_str("];\n");
    println!("cargo::rerun-if-changed={}", dir.display());
    let target = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("app_files.rs");
    std::fs::write(target, out).unwrap();
}

/// The `.ry` files under `dir`, but in hidden folders (`.rymo`, `.git`) and `target`.
fn collect(root: &Path, dir: &Path, files: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "dist" {
            continue;
        }
        if path.is_dir() {
            collect(root, &path, files);
        } else if name.ends_with(".ry") {
            let relative = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            files.push((relative, path));
        }
    }
}
