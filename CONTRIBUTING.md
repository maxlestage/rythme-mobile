# Contributing

Thank you! Issues and pull requests are welcome, in English, French or Spanish.

## The parts

| Folder | What | Checked by |
|---|---|---|
| `crates/rymo` | the command line tool | `cargo test`, `cargo clippy` |
| `crates/rymo-engine` | what the engines share | `cargo test` |
| `crates/rymo-android` | the Android engine | `cargo clippy --target aarch64-linux-android` |
| `crates/rymo-ios` | the iOS engine | `cargo test`, `cargo clippy --target aarch64-apple-ios`, the simulator in `apps.yml` |
| `template` | the app of `rymo new` (and of the site) | `rymo check template`, the workflow `apps.yml` |
| `site` | the presentation site (Rythme + Facile) | `facile check site`, `facile test site` |

## Before a pull request

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
facile test site
```

- Rust: edition 2024, stable toolchain, no `unsafe` but at the edge with Android.
- Rythme: the code of the site and of the template is Rythme only. The texts
  of the site are in `site/i18n.ry`, in the three languages, with the same keys.
- The site is mobile first: nothing may scroll sideways, from 320 px up.

From a phone: edit a file on github.com and open the pull request from there;
the workflows run every check.
