//! `error-sites [--check | --update]`: a ratchet on the ways to show an
//! error that bypass the notice router.
//!
//! An error is reported once, as a notice (`AppHandle::report`); the
//! router decides where it shows: in place, as a toast, in the Notices
//! panel. Code that builds a toast, a free-text badge or a red label
//! itself shows an error the history never sees, cut to a line and not
//! copyable. egui-pop draws its own errors too, so its crates follow the
//! rule they ask of applications. The old sites are too many to move at
//! once, so their number per file and kind is written down in
//! `xtask/error-sites.allow` and may only go down:
//!
//! - a file with more sites of a kind than its allowlist, or with sites of
//!   a kind it has no line for, fails;
//! - a file with fewer sites than its allowlist fails too, asking for
//!   `cargo xtask error-sites --update`, so the allowlist never stays high;
//! - `--update` lowers the allowlist (and drops what fell to zero); it
//!   never raises it.
//!
//! The kinds ([`KINDS`]), found over the code with comments, strings and
//! `#[cfg(test)]` items blanked (test files are skipped), white space
//! ignored:
//!
//! - `toast`: a path through `Toast::` (`Toast::error(..)`): a toast built
//!   outside the router;
//! - `indicator_text`: `Indicator::text(..)` whose argument is not a
//!   string literal: a badge carrying a message, which a badge cuts;
//! - `text_tone_danger`: `text_tone(Tone::Danger, ..)`: an error drawn as
//!   a red line instead of a `Note`;
//! - `colored_label`: `colored_label(..)`, any colour;
//! - `status_danger_label`: `status.danger` in a statement that colours
//!   text (`colored_label`, `text_tone`, `.color(`, `RichText`, `Label`,
//!   `text_color`).
//!
//! pr-lint runs `error-sites --check`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The allowlist, relative to the workspace root.
pub const BASELINE: &str = "xtask/error-sites.allow";

/// The folders scanned, relative to the workspace root.
pub const SCANNED: &[&str] = &["crates"];

/// The kinds of site, in the allowlist's order.
pub const KINDS: &[&str] = &[
    "toast",
    "indicator_text",
    "text_tone_danger",
    "colored_label",
    "status_danger_label",
];

/// What to use instead, per kind.
fn instead(kind: &str) -> &'static str {
    match kind {
        "toast" | "text_tone_danger" | "status_danger_label" | "colored_label" => {
            "raise a notice (`AppHandle::report`) and let the router show it, or draw it with `Note`"
        }
        "indicator_text" => {
            "a badge says a count or a short literal; a message is a notice or a `Note`"
        }
        _ => "raise a notice (`AppHandle::report`)",
    }
}

/// What makes a statement holding `status.danger` one that colours text.
const LABEL_TOKENS: &[&str] = &[
    "colored_label",
    "text_tone",
    ".color(",
    "RichText",
    "Label",
    "text_color",
];

/// Sites per kind of one file.
pub type Kinds = BTreeMap<String, usize>;

/// Sites per file (relative to the workspace root), per kind.
pub type Found = BTreeMap<String, Kinds>;

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The sites of one source file: their kind and line (from 0).
pub fn sites(text: &str) -> Vec<(&'static str, usize)> {
    let original: Vec<char> = text.chars().collect();
    // Blanking keeps every char in place, so an index into `code` is one
    // into `original`.
    let code: Vec<char> = strip_tests(&strip_comments_and_strings(text))
        .chars()
        .collect();
    let mut compact = Vec::new();
    let mut at = Vec::new();
    let mut line_of = Vec::new();
    let mut line = 0;
    for (i, ch) in code.iter().enumerate() {
        if !ch.is_whitespace() {
            compact.push(*ch);
            at.push(i);
            line_of.push(line);
        }
        if *ch == '\n' {
            line += 1;
        }
    }
    let s: String = compact.iter().collect();
    // The char indices in `compact` where `needle` starts a word.
    let hits = |needle: &str| -> Vec<usize> {
        s.match_indices(needle)
            .map(|(byte, _)| s[..byte].chars().count())
            .filter(|ci| *ci == 0 || !is_ident(compact[ci - 1]))
            .collect()
    };
    let mut out = Vec::new();
    for ci in hits("Toast::") {
        out.push(("toast", line_of[ci]));
    }
    for ci in hits("Indicator::text(") {
        let open = ci + "Indicator::text(".len() - 1;
        // The argument, read in the original text: blanked strings are gone.
        let mut i = at[open] + 1;
        while original.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        let literal = match original.get(i) {
            Some('"') => true,
            Some('r') => matches!(original.get(i + 1), Some('"' | '#')),
            _ => false,
        };
        if !literal {
            out.push(("indicator_text", line_of[ci]));
        }
    }
    for ci in hits("text_tone(") {
        let from = ci + "text_tone(".len();
        let path: String = compact[from..]
            .iter()
            .take_while(|c| is_ident(**c) || **c == ':')
            .collect();
        if path == "Tone::Danger" || path.ends_with("::Tone::Danger") {
            out.push(("text_tone_danger", line_of[ci]));
        }
    }
    for ci in hits("colored_label(") {
        out.push(("colored_label", line_of[ci]));
    }
    for ci in hits("status.danger") {
        let end = ci + "status.danger".len();
        if compact.get(end).is_some_and(|c| is_ident(*c)) {
            continue;
        }
        let bound = |c: &char| matches!(c, ';' | '{' | '}' | ',');
        let start = compact[..ci].iter().rposition(bound).map_or(0, |p| p + 1);
        let stop = compact[end..]
            .iter()
            .position(bound)
            .map_or(compact.len(), |p| end + p);
        let statement: String = compact[start..stop].iter().collect();
        if LABEL_TOKENS.iter().any(|t| statement.contains(t)) {
            out.push(("status_danger_label", line_of[ci]));
        }
    }
    out.sort_by_key(|(_, line)| *line);
    out
}

/// The sites of one source file, counted per kind.
pub fn count(text: &str) -> Kinds {
    let mut kinds = Kinds::new();
    for (kind, _) in sites(text) {
        *kinds.entry(kind.to_string()).or_default() += 1;
    }
    kinds
}

/// Whether a path is test code (a `tests/` folder or a `tests.rs`).
fn test_path(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    let dirs = &parts[..parts.len().saturating_sub(1)];
    dirs.contains(&"tests") || dirs.contains(&"benches") || parts.last() == Some(&"tests.rs")
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            walk(&path, files);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
}

/// Every file of the scanned folders with sites, by its path relative to
/// the workspace root.
pub fn scan(root: &Path) -> Found {
    let mut files = Vec::new();
    for dir in SCANNED {
        walk(&root.join(dir), &mut files);
    }
    files.sort();
    let mut out = Found::new();
    for path in files {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if test_path(&rel) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let kinds = count(&text);
        if !kinds.is_empty() {
            out.insert(rel, kinds);
        }
    }
    out
}

/// Reads the allowlist: a `[kind]` section per kind, `"path" = count`
/// lines under it.
pub fn parse_baseline(text: &str) -> Result<Found, String> {
    let mut out = Found::new();
    let mut kind: Option<&str> = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(k) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            kind = Some(KINDS.iter().copied().find(|x| *x == k).ok_or_else(|| {
                format!(
                    "{BASELINE}:{}: unknown kind `{k}` (kinds: {})",
                    i + 1,
                    KINDS.join(", ")
                )
            })?);
            continue;
        }
        let bad = || format!("{BASELINE}:{}: expected `\"path\" = count`", i + 1);
        let kind = kind.ok_or_else(|| format!("{BASELINE}:{}: a line before any [kind]", i + 1))?;
        let (key, value) = line.split_once('=').ok_or_else(bad)?;
        let key = key
            .trim()
            .strip_prefix('"')
            .and_then(|k| k.strip_suffix('"'))
            .ok_or_else(bad)?;
        let value: usize = value.trim().parse().map_err(|_| bad())?;
        let kinds = out.entry(key.to_string()).or_default();
        if value == 0 || kinds.insert(kind.to_string(), value).is_some() {
            return Err(format!(
                "{BASELINE}:{}: `{key}` is listed twice under [{kind}] or with no site",
                i + 1
            ));
        }
    }
    Ok(out)
}

const HEADER: &str = "\
# Error sites that bypass the notice router, per kind and file (see `cargo
# xtask error-sites` and xtask/src/error_sites.rs for what is counted). An
# error is raised as a notice; a count here may only go down, and a file
# not listed under a kind has none. Written by `cargo xtask error-sites
# --update`, which only lowers it.
";

pub fn render_baseline(found: &Found) -> String {
    let mut out = HEADER.to_string();
    for kind in KINDS {
        let files: Vec<(&String, usize)> = found
            .iter()
            .filter_map(|(f, k)| k.get(*kind).filter(|n| **n > 0).map(|n| (f, *n)))
            .collect();
        if files.is_empty() {
            continue;
        }
        let _ = writeln!(out, "\n[{kind}]");
        for (file, n) in files {
            let _ = writeln!(out, "\"{file}\" = {n}");
        }
    }
    out
}

/// What the comparison found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    /// Counts above the allowlist: the ratchet's failures.
    pub up: Vec<String>,
    /// Counts below the allowlist: it is stale.
    pub down: Vec<String>,
}

fn get(found: &Found, file: &str, kind: &str) -> usize {
    found
        .get(file)
        .and_then(|k| k.get(kind))
        .copied()
        .unwrap_or(0)
}

/// Compares the sites found with the allowlist.
pub fn compare(found: &Found, baseline: &Found) -> Verdict {
    let mut verdict = Verdict::default();
    let files: std::collections::BTreeSet<&String> = found.keys().chain(baseline.keys()).collect();
    for file in files {
        for kind in KINDS {
            let (n, allowed) = (get(found, file, kind), get(baseline, file, kind));
            if n > allowed {
                verdict.up.push(format!(
                    "{file}: {n} {kind} site(s), {allowed} allowed: {}",
                    instead(kind)
                ));
            } else if n < allowed {
                verdict
                    .down
                    .push(format!("{file}: {n} {kind} site(s), down from {allowed}"));
            }
        }
    }
    verdict
}

/// The allowlist `--update` writes: what was found where it is lower, the
/// old value elsewhere; never higher, never a new file or kind.
pub fn lowered(found: &Found, baseline: &Found) -> Found {
    let mut out = Found::new();
    for (file, kinds) in baseline {
        for (kind, allowed) in kinds {
            let n = get(found, file, kind).min(*allowed);
            if n > 0 {
                out.entry(file.clone()).or_default().insert(kind.clone(), n);
            }
        }
    }
    out
}

fn read_baseline(root: &Path) -> Result<Option<Found>, String> {
    match std::fs::read_to_string(root.join(BASELINE)) {
        Ok(text) => parse_baseline(&text).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{BASELINE}: {e}")),
    }
}

/// What `--check` reports: a count gone up, a stale allowlist, or none.
pub fn problems(root: &Path) -> Vec<String> {
    let baseline = match read_baseline(root) {
        Ok(Some(b)) => b,
        Ok(None) => {
            return vec![format!(
                "{BASELINE} is missing: `cargo xtask error-sites --update` writes it"
            )];
        }
        Err(e) => return vec![e],
    };
    let verdict = compare(&scan(root), &baseline);
    let mut out = verdict.up;
    if !verdict.down.is_empty() {
        out.extend(verdict.down);
        out.push(format!(
            "{BASELINE} is stale: run `cargo xtask error-sites --update` and commit it"
        ));
    }
    out
}

/// `--update`: lowers the allowlist to what is found (the first one is
/// what is there today); returns the counts that went up, which it did not
/// write.
pub fn update(root: &Path) -> Result<Vec<String>, String> {
    let found = scan(root);
    let (next, up) = match read_baseline(root)? {
        None => (found, Vec::new()),
        Some(baseline) => (lowered(&found, &baseline), compare(&found, &baseline).up),
    };
    std::fs::write(root.join(BASELINE), render_baseline(&next))
        .map_err(|e| format!("{BASELINE}: {e}"))?;
    let total: usize = next.values().flat_map(BTreeMap::values).sum();
    println!("{BASELINE}: {total} error sites in {} files.", next.len());
    Ok(up)
}

/// Runs the task: `cargo xtask error-sites [--check | --update]`.
pub fn error_sites(args: &[String]) -> Result<(), String> {
    let root = crate::root();
    let problems = match args {
        [] => problems(&root),
        [a] if a == "--check" => problems(&root),
        [a] if a == "--update" => update(&root)?,
        _ => return Err("usage: cargo xtask error-sites [--check | --update]".into()),
    };
    if problems.is_empty() {
        println!("Error sites: none added, allowlist up to date.");
        return Ok(());
    }
    for p in &problems {
        eprintln!("error-sites: {p}");
    }
    Err(format!("{} error-site problem(s)", problems.len()))
}

/// Replaces comments and string and char literals by spaces, keeping
/// every char in place (newlines too), so an index or a line into the
/// result is one into the source.
fn strip_comments_and_strings(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let blank = |ch: char| if ch == '\n' { '\n' } else { ' ' };
    let mut out: Vec<char> = Vec::with_capacity(c.len());
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied();
        let word_before = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_');
        let end = if c[i] == '/' && next == Some('/') {
            c[i..]
                .iter()
                .position(|ch| *ch == '\n')
                .map_or(c.len(), |p| i + p)
        } else if c[i] == '/' && next == Some('*') {
            let (mut j, mut depth) = (i, 0usize);
            while j < c.len() {
                if c[j] == '/' && c.get(j + 1) == Some(&'*') {
                    depth += 1;
                    j += 2;
                } else if c[j] == '*' && c.get(j + 1) == Some(&'/') {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            j.min(c.len())
        } else if c[i] == 'r' && !word_before && matches!(next, Some('"' | '#')) {
            let mut j = i + 1;
            let mut hashes = 0;
            while c.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if c.get(j) == Some(&'"') {
                j += 1;
                while j < c.len()
                    && !(c[j] == '"' && (1..=hashes).all(|k| c.get(j + k) == Some(&'#')))
                {
                    j += 1;
                }
                (j + 1 + hashes).min(c.len())
            } else {
                i + 1
            }
        } else if c[i] == '"' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '"' {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            (j + 1).min(c.len())
        } else if c[i] == '\'' && next == Some('\\') {
            c[i + 2..]
                .iter()
                .position(|ch| *ch == '\'')
                .map_or(c.len(), |p| i + 3 + p)
        } else if c[i] == '\'' && c.get(i + 2) == Some(&'\'') {
            i + 3
        } else {
            out.push(c[i]);
            i += 1;
            continue;
        };
        out.extend(c[i..end].iter().map(|ch| blank(*ch)));
        i = end;
    }
    out.into_iter().collect()
}

/// Blanks every item behind `#[cfg(test)]` (a module, a function, a
/// `mod x;` declaration), keeping every char in place. Expects comments
/// and strings already blanked, so braces are code braces.
fn strip_tests(code: &str) -> String {
    let mut c: Vec<char> = code.chars().collect();
    let attr: Vec<char> = "#[cfg(test)]".chars().collect();
    let mut i = 0;
    while i + attr.len() <= c.len() {
        if c[i..i + attr.len()] != attr[..] {
            i += 1;
            continue;
        }
        let (mut j, mut depth) = (i + attr.len(), 0usize);
        while j < c.len() {
            match c[j] {
                '{' => depth += 1,
                '}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        break;
                    }
                }
                ';' if depth == 0 => break,
                _ => {}
            }
            j += 1;
        }
        let end = (j + 1).min(c.len());
        for ch in &mut c[i..end] {
            if *ch != '\n' {
                *ch = ' ';
            }
        }
        i = end;
    }
    c.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(pairs: &[(&str, usize)]) -> Kinds {
        pairs.iter().map(|(k, n)| ((*k).to_string(), *n)).collect()
    }

    fn found(entries: &[(&str, &[(&str, usize)])]) -> Found {
        entries
            .iter()
            .map(|(f, k)| ((*f).to_string(), kinds(k)))
            .collect()
    }

    #[test]
    fn error_sites_counts_every_kind() {
        let src = r#"
fn f(ui: &mut Ui, t: &Tokens, e: String) {
    toasts.notify(Toast::error(&e));
    let b = egui_pop::api::toasts::Toast::warning("x");
    let i = Indicator::text(e.clone());
    ui.text_tone(Tone::Danger, e.as_str());
    ui.text_tone(
        egui_pop::core::indicator::Tone::Danger,
        "multi-line",
    );
    ui.colored_label(t.status.danger, e);
    ui.label(RichText::new(e).color(t.status.danger));
}
"#;
        assert_eq!(
            count(src),
            kinds(&[
                ("toast", 2),
                ("indicator_text", 1),
                ("text_tone_danger", 2),
                ("colored_label", 1),
                ("status_danger_label", 2),
            ])
        );
    }

    #[test]
    fn error_sites_skips_literals_comments_strings_tests_and_lookalikes() {
        let src = r#"
fn f(ui: &mut Ui, t: &Tokens) {
    // ui.colored_label(t.status.danger, "x"); Toast::error("x")
    let s = "Toast::error(e) colored_label(";
    let a = Indicator::text("New");
    let b = Indicator::text( r"raw" );
    ui.text_tone(Tone::Warning, "careful");
    let bg = Fill(t.status.danger);
    let n = MyToast::new();
}
#[cfg(test)]
mod tests {
    fn g() { Toast::error("in a test"); }
}
"#;
        assert_eq!(count(src), Kinds::new());
    }

    #[test]
    fn error_sites_stripping_keeps_every_char_in_place() {
        let src = "a(\"x // y\", 'c', '\\n', r#\"z\"#) // tail\n/* b /* c */ */ d\n";
        let out = strip_comments_and_strings(src);
        assert_eq!(out.chars().count(), src.chars().count());
        assert_eq!(out.lines().count(), src.lines().count());
        assert!(!out.contains('x') && !out.contains("tail") && !out.contains('b'));
        assert!(out.contains('d') && out.starts_with("a("));
    }

    #[test]
    fn error_sites_test_paths_are_skipped() {
        assert!(test_path("crates/a/tests/it/x.rs"));
        assert!(test_path("crates/a/src/tests.rs"));
        assert!(!test_path("crates/a/src/shell.rs"));
    }

    #[test]
    fn error_sites_a_planted_site_fails_the_ratchet() {
        let baseline = found(&[("crates/a/src/x.rs", &[("toast", 1)])]);
        // One more toast in a listed file, and a kind a file had none of.
        let head = found(&[
            ("crates/a/src/x.rs", &[("toast", 2)]),
            ("crates/b/src/y.rs", &[("colored_label", 1)]),
        ]);
        let v = compare(&head, &baseline);
        assert_eq!(v.up.len(), 2, "{v:?}");
        assert!(v.up[0].contains("crates/a/src/x.rs: 2 toast site(s), 1 allowed"));
        assert!(v.up[1].contains("crates/b/src/y.rs: 1 colored_label site(s), 0 allowed"));
        assert!(v.down.is_empty());
        // --update writes no higher a count, nor the new file.
        assert_eq!(lowered(&head, &baseline), baseline);
    }

    #[test]
    fn error_sites_a_removed_site_shrinks_the_allowlist() {
        let baseline = found(&[
            ("crates/a/src/x.rs", &[("toast", 2), ("colored_label", 1)]),
            ("crates/b/src/y.rs", &[("text_tone_danger", 1)]),
        ]);
        let head = found(&[("crates/a/src/x.rs", &[("toast", 1), ("colored_label", 1)])]);
        let v = compare(&head, &baseline);
        assert!(v.up.is_empty(), "{v:?}");
        assert_eq!(v.down.len(), 2, "a stale allowlist fails too: {v:?}");
        let next = lowered(&head, &baseline);
        assert_eq!(next, head);
        assert_eq!(compare(&head, &next), Verdict::default());
    }

    #[test]
    fn error_sites_planted_in_a_tree_fails_then_update_shrinks() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target")
            .join(format!("xtask-error-sites-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let src = dir.join("crates/a/src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(dir.join("xtask")).unwrap();
        let file = src.join("lib.rs");
        let one = "fn f() { t.notify(Toast::error(e)); }\n";
        std::fs::write(&file, one).unwrap();
        assert_eq!(update(&dir).unwrap(), Vec::<String>::new());
        assert!(problems(&dir).is_empty());
        // Planted: a second toast fails the check, and --update keeps 1.
        std::fs::write(&file, format!("{one}fn g() {{ Toast::info(x); }}\n")).unwrap();
        assert_eq!(problems(&dir).len(), 1, "{:?}", problems(&dir));
        assert_eq!(update(&dir).unwrap().len(), 1);
        let allow = std::fs::read_to_string(dir.join(BASELINE)).unwrap();
        assert!(allow.contains("\"crates/a/src/lib.rs\" = 1"), "{allow}");
        // Removed: the check asks for --update, which drops the file.
        std::fs::write(&file, "fn f() {}\n").unwrap();
        assert!(problems(&dir).iter().any(|p| p.contains("is stale")));
        assert_eq!(update(&dir).unwrap(), Vec::<String>::new());
        let allow = std::fs::read_to_string(dir.join(BASELINE)).unwrap();
        assert!(!allow.contains("lib.rs"), "{allow}");
        assert!(problems(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn error_sites_baseline_round_trips_and_refuses_nonsense() {
        let f = found(&[
            ("crates/a/src/x.rs", &[("toast", 2), ("colored_label", 1)]),
            ("crates/b/src/y.rs", &[("text_tone_danger", 3)]),
        ]);
        assert_eq!(parse_baseline(&render_baseline(&f)).unwrap(), f);
        assert!(parse_baseline("[nope]\n").is_err());
        assert!(parse_baseline("\"a.rs\" = 1\n").is_err());
        assert!(parse_baseline("[toast]\n\"a.rs\" = 0\n").is_err());
        assert!(parse_baseline("[toast]\n\"a.rs\" = 1\n\"a.rs\" = 2\n").is_err());
    }

    #[test]
    fn error_sites_committed_allowlist_matches_the_tree() {
        assert_eq!(problems(&crate::root()), Vec::<String>::new());
    }
}
