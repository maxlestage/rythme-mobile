//! A new app (`rymo new`) and what an app says about itself.
//!
//! An app has no configuration file: its name is the `title` of its
//! window in `app.ry`, its Android id comes from that name. `RYMO_ID`
//! gives another id (`com.example.tempo`) when it matters, for a store.

use std::path::Path;

/// The files of a new app: the same as the folder `template` of the repository.
const TEMPLATE: &[(&str, &str)] = &[
    ("app.ry", include_str!("../../../template/app.ry")),
    ("README.md", include_str!("../../../template/README.md")),
    (".gitignore", include_str!("../../../template/.gitignore")),
    (".github/workflows/android.yml", include_str!("../../../template/.github/workflows/android.yml")),
];

pub fn new(dir: &Path) -> Result<(), String> {
    if dir.exists() && dir.read_dir().map(|mut d| d.next().is_some()).unwrap_or(true) {
        return Err(format!("{} already exists and is not empty: choose another name", dir.display()));
    }
    let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "app".into());
    let title = title_case(&name);
    for (path, content) in TEMPLATE {
        let target = dir.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let content = if *path == "app.ry" { content.replace("\"Tempo\"", &format!("{title:?}")) } else { content.to_string() };
        std::fs::write(&target, content).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    println!("✓ {} is ready: its whole code is in {}", title, dir.join("app.ry").display());
    println!();
    println!("  cd {}", dir.display());
    println!("  rymo run              to try it on this computer");
    println!("  rymo build android    to make the APK");
    println!();
    println!("Or put the folder on GitHub: each push builds the APK in the Releases.");
    Ok(())
}

/// "my-app" → "My App".
fn title_case(name: &str) -> String {
    name.split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// What an app says about itself.
#[derive(Debug, PartialEq)]
pub struct Info {
    /// Shown under the icon of the phone: the `title` of `app.ry`.
    pub name: String,
    /// The name of its files: `tempo` (letters, digits and `_`).
    pub slug: String,
    /// The Android id: `app.rythme.tempo`, or `RYMO_ID`.
    pub id: String,
}

pub fn info(source: &str, folder: &str) -> Info {
    let name = title_in(source).unwrap_or_else(|| title_case(folder));
    let mut slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    if slug.is_empty() || slug.starts_with(|c: char| c.is_ascii_digit()) {
        slug = format!("app_{slug}").trim_end_matches('_').to_string();
    }
    let id = std::env::var("RYMO_ID").ok().filter(|id| !id.is_empty()).unwrap_or_else(|| format!("app.rythme.{slug}"));
    Info { name, slug, id }
}

/// The first `title: "..."` of the program.
fn title_in(source: &str) -> Option<String> {
    let start = source.find("title:")? + "title:".len();
    let rest = source[start..].trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string()).filter(|t| !t.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_the_title_of_the_window() {
        let i = info("app({title: \"Tempo Pro\" width: 360} s step view)", "x");
        assert_eq!(i.name, "Tempo Pro");
        assert_eq!(i.slug, "tempo_pro");
        assert_eq!(i.id, "app.rythme.tempo_pro");
    }

    #[test]
    fn without_a_title_the_folder_names_the_app() {
        let i = info("play({width: 10} 0 step draw)", "my-game");
        assert_eq!(i.name, "My Game");
        assert_eq!(i.slug, "my_game");
        let i = info("", "2048");
        assert_eq!(i.slug, "app_2048");
    }

    #[test]
    fn a_new_app_is_the_template_with_its_name() {
        let dir = std::env::temp_dir().join(format!("rymo-new-{}", std::process::id())).join("beat-box");
        new(&dir).unwrap();
        let app = std::fs::read_to_string(dir.join("app.ry")).unwrap();
        assert!(app.contains("title: \"Beat Box\""));
        assert!(dir.join(".github/workflows/android.yml").is_file());
        assert!(new(&dir).is_err(), "never written over");
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }
}
