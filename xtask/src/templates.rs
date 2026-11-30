//! The templates' egui-pop version: the `default` of the
//! `[placeholders.egui_pop_version]` table in each template's
//! `cargo-generate.toml` follows the facade's `MAJOR.MINOR`.
//!
//! `cargo xtask release-notes` rewrites it when a release raises the
//! facade; `cargo xtask templates --check` (pr-lint) fails when it lags,
//! so a release pull request that forgot it goes red itself.

use std::fs;
use std::path::Path;

use crate::publish;

/// The templates' `cargo-generate.toml`, relative to the workspace's root.
pub const FILES: [&str; 2] = [
    "templates/app/cargo-generate.toml",
    "templates/extension/cargo-generate.toml",
];

/// The table whose `default` is the egui-pop version.
const TABLE: &str = "[placeholders.egui_pop_version]";

/// `0.23.1` gives `0.23`.
pub fn major_minor(version: &str) -> Option<String> {
    let mut parts = version.split('.');
    let major = parts.next().filter(|p| !p.is_empty())?;
    let minor = parts.next().filter(|p| !p.is_empty())?;
    Some(format!("{major}.{minor}"))
}

/// The index of the `default = "…"` line inside [`TABLE`], and its value.
fn find_default(text: &str) -> Option<(usize, String)> {
    let mut inside = false;
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            inside = trimmed == TABLE;
            continue;
        }
        if inside
            && let Some(rest) = trimmed.strip_prefix("default")
            && let Some(value) = rest.trim_start().strip_prefix('=')
        {
            return Some((i, value.trim().trim_matches('"').to_string()));
        }
    }
    None
}

/// The egui-pop version a template's `cargo-generate.toml` proposes.
pub fn default_of(text: &str) -> Option<String> {
    find_default(text).map(|(_, v)| v)
}

/// The text with only the `default` line of [`TABLE`] set to `version`.
pub fn with_default(text: &str, version: &str) -> Result<String, String> {
    let (index, _) =
        find_default(text).ok_or_else(|| format!("no `default = \"...\"` line under {TABLE}"))?;
    let mut out = String::with_capacity(text.len());
    for (i, line) in text.split_inclusive('\n').enumerate() {
        if i == index {
            let indent = &line[..line.len() - line.trim_start().len()];
            let eol = if line.ends_with("\r\n") {
                "\r\n"
            } else if line.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            out.push_str(&format!("{indent}default = \"{version}\"{eol}"));
        } else {
            out.push_str(line);
        }
    }
    Ok(out)
}

/// The facade's `MAJOR.MINOR`, from the workspace's metadata.
fn facade_minor() -> Result<String, String> {
    let packages = publish::packages()?;
    let facade = packages
        .iter()
        .find(|p| p.name == crate::release::FACADE)
        .ok_or("the egui-pop crate is not in the workspace")?;
    major_minor(&facade.version)
        .ok_or_else(|| format!("egui-pop's version `{}` has no minor", facade.version))
}

/// Sets every template's default to `version`; returns the files changed.
pub fn sync(root: &Path, version: &str) -> Result<Vec<&'static str>, String> {
    let mut changed = Vec::new();
    for file in FILES {
        let path = root.join(file);
        let text = fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))?;
        let new = with_default(&text, version).map_err(|e| format!("{file}: {e}"))?;
        if new != text {
            fs::write(&path, new).map_err(|e| format!("{file}: {e}"))?;
            changed.push(file);
        }
    }
    Ok(changed)
}

/// The templates whose default differs from `version`, with what they say.
pub fn lagging(root: &Path, version: &str) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    for file in FILES {
        let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
        match default_of(&text) {
            Some(v) if v == version => {}
            Some(v) => problems.push(format!(
                "{file}: {TABLE} default is \"{v}\", egui-pop is {version}"
            )),
            None => problems.push(format!("{file}: no `default = \"...\"` line under {TABLE}")),
        }
    }
    Ok(problems)
}

/// `cargo xtask templates [--check]`.
pub fn templates(args: &[String]) -> Result<(), String> {
    let mut check = false;
    for a in args {
        match a.as_str() {
            "--check" => check = true,
            other => return Err(format!("templates: unknown argument `{other}`")),
        }
    }
    let root = crate::root();
    let version = facade_minor()?;
    if check {
        let problems = lagging(&root, &version)?;
        if !problems.is_empty() {
            return Err(format!(
                "the templates' egui-pop version lags:\n  {}\n\
                 Run `cargo xtask templates` to set it (release-notes does it on a release).",
                problems.join("\n  ")
            ));
        }
        println!("the templates propose egui-pop {version}");
        return Ok(());
    }
    let changed = sync(&root, &version)?;
    if changed.is_empty() {
        println!("the templates already propose egui-pop {version}");
    } else {
        println!("set to egui-pop {version}: {}", changed.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
[template]
cargo_generate_version = \">=0.21\"

[placeholders.egui_pop_version]
type = \"string\"
prompt = \"Which egui-pop version?\"
default = \"0.22\"

[placeholders.egui_version]
type = \"string\"
default = \"0.37\"
";

    #[test]
    fn the_minor_drops_the_patch() {
        assert_eq!(major_minor("0.23.1").as_deref(), Some("0.23"));
        assert_eq!(major_minor("1.0.0-rc.1").as_deref(), Some("1.0"));
        assert_eq!(major_minor("3"), None);
    }

    #[test]
    fn only_the_egui_pop_default_is_read_and_rewritten() {
        assert_eq!(default_of(SAMPLE).as_deref(), Some("0.22"));
        let new = with_default(SAMPLE, "0.23").unwrap();
        assert_eq!(
            new,
            SAMPLE.replace("default = \"0.22\"", "default = \"0.23\"")
        );
        assert!(
            new.contains("default = \"0.37\""),
            "egui's default untouched"
        );
        assert_eq!(with_default(&new, "0.23").unwrap(), new);
    }

    #[test]
    fn a_template_without_the_table_is_refused() {
        let text = "[placeholders.egui_version]\ndefault = \"0.37\"\n";
        assert_eq!(default_of(text), None);
        assert!(with_default(text, "0.23").is_err());
    }

    #[test]
    fn the_shipped_templates_match_the_facade() {
        let version = facade_minor().unwrap();
        assert_eq!(
            lagging(&crate::root(), &version).unwrap(),
            Vec::<String>::new()
        );
    }
}
