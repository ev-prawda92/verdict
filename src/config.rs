//! Per-repository settings, read from `.verdict.toml` at the repository root.
//!
//! Every setting has a default, so the file is optional and can be as short as one
//! line. A broken file never stops verdict: it falls back to the defaults and says why.

use serde::Deserialize;
use std::path::Path;

pub const FILE_NAME: &str = ".verdict.toml";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Paths verdict ignores completely (globs, e.g. `vendor/**`, `*.gen.go`).
    pub ignore: Vec<String>,
    pub checks: Checks,
    pub co_change: CoChange,
    pub untested: Untested,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Checks {
    pub worktree_overlaps: bool,
    pub co_change: bool,
    pub untested: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CoChange {
    /// Recent commits to learn from.
    pub history: usize,
    /// The pair must have changed together at least this many times...
    pub min_count: usize,
    /// ...and in at least this share (0 to 1) of the changed file's commits.
    pub min_confidence: f64,
    /// Commits touching more files than this are skipped.
    pub max_commit_files: usize,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Untested {
    /// Code changes smaller than this many non-blank lines are not flagged.
    pub min_lines: usize,
    /// Code that never needs a test change (globs).
    pub ignore: Vec<String>,
    /// Extra files that count as tests, beyond verdict's built-in patterns (globs).
    /// A change to one of these covers code anywhere in the repository.
    pub test_paths: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ignore: Vec::new(),
            checks: Checks::default(),
            co_change: CoChange::default(),
            untested: Untested::default(),
        }
    }
}

impl Default for Checks {
    fn default() -> Self {
        Self {
            worktree_overlaps: true,
            co_change: true,
            untested: true,
        }
    }
}

impl Default for CoChange {
    fn default() -> Self {
        Self {
            history: 200,
            min_count: 3,
            min_confidence: 0.5,
            max_commit_files: 30,
        }
    }
}

impl Default for Untested {
    fn default() -> Self {
        Self {
            min_lines: 10,
            ignore: Vec::new(),
            test_paths: Vec::new(),
        }
    }
}

impl Config {
    /// Parses and checks the contents of a `.verdict.toml`.
    pub fn parse(text: &str) -> Result<Config, String> {
        let config: Config = toml::from_str(text).map_err(|e| e.to_string())?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.co_change.min_confidence) {
            return Err("co_change.min_confidence must be between 0 and 1".to_string());
        }
        if !(1..=10_000).contains(&self.co_change.history) {
            return Err("co_change.history must be between 1 and 10000".to_string());
        }
        if self.co_change.min_count == 0 || self.co_change.max_commit_files == 0 {
            return Err("co_change.min_count and co_change.max_commit_files must be at least 1".to_string());
        }
        Ok(())
    }

    pub fn is_ignored(&self, path: &str) -> bool {
        matches_any(&self.ignore, path)
    }

    pub fn is_extra_test(&self, path: &str) -> bool {
        matches_any(&self.untested.test_paths, path)
    }

    pub fn needs_no_test(&self, path: &str) -> bool {
        matches_any(&self.untested.ignore, path)
    }
}

/// Loads `.verdict.toml` from `root`. A missing file gives the defaults; a broken
/// one gives the defaults plus a message saying what to fix.
pub fn load(root: &Path) -> (Config, Option<String>) {
    match std::fs::read_to_string(root.join(FILE_NAME)) {
        Err(_) => (Config::default(), None),
        Ok(text) => match Config::parse(&text) {
            Ok(config) => (config, None),
            Err(e) => (
                Config::default(),
                Some(format!("{FILE_NAME} was not used, so defaults apply: {}", e.trim())),
            ),
        },
    }
}

fn matches_any(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|p| glob_match(p, path))
}

/// Matches a repo-relative path against a gitignore-style glob.
///
/// - `*` matches within one folder level, `?` matches one character, and `**` matches
///   any number of folder levels.
/// - A pattern with no `/` matches the file or folder name at any depth (`*.gen.go`).
/// - A pattern ending in `/` matches everything under that folder (`vendor/`).
pub fn glob_match(pattern: &str, path: &str) -> bool {
    let pattern = pattern.trim().trim_start_matches("./");
    if pattern.is_empty() {
        return false;
    }
    let mut pattern = pattern.to_string();
    if pattern.ends_with('/') {
        pattern.push_str("**");
    }
    let anchored = pattern.trim_end_matches("/**").contains('/');
    let pattern = if anchored {
        pattern.trim_start_matches('/').to_string()
    } else {
        format!("**/{pattern}")
    };
    let pat: Vec<&str> = pattern.split('/').collect();
    let segs: Vec<&str> = path.split('/').collect();
    // A pattern that names a folder also covers everything inside it.
    match_segments(&pat, &segs) || (!pattern.ends_with("**") && {
        let mut with_children = pat.clone();
        with_children.push("**");
        match_segments(&with_children, &segs)
    })
}

fn match_segments(pat: &[&str], segs: &[&str]) -> bool {
    match pat.split_first() {
        None => segs.is_empty(),
        Some((&"**", rest)) => (0..=segs.len()).any(|i| match_segments(rest, &segs[i..])),
        Some((p, rest)) => match segs.split_first() {
            Some((s, srest)) => match_name(p.as_bytes(), s.as_bytes()) && match_segments(rest, srest),
            None => false,
        },
    }
}

fn match_name(p: &[u8], s: &[u8]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((b'*', rest)) => (0..=s.len()).any(|i| match_name(rest, &s[i..])),
        Some((b'?', rest)) => !s.is_empty() && match_name(rest, &s[1..]),
        Some((c, rest)) => s.first() == Some(c) && match_name(rest, &s[1..]),
    }
}

/// The file `verdict init` writes: every setting, at its default, explained.
pub const TEMPLATE: &str = r#"# verdict settings for this repository. Every line is optional: delete what you
# don't change. Commit this file so your whole team shares it.

# Paths verdict ignores completely. Globs: * matches within a folder, ** matches
# any number of folders, a pattern without / matches a name at any depth.
ignore = [
  # "vendor/",
  # "*.gen.go",
]

[checks]
worktree_overlaps = true   # files also changed in another worktree or branch
co_change = true           # files that usually change with yours but didn't
untested = true            # changed code with no test change beside it

[co_change]
history = 200              # recent commits to learn from
min_count = 3              # changed together at least this many times
min_confidence = 0.5       # ...and in at least this share of your file's commits
max_commit_files = 30      # skip bigger commits (mass renames, formatting)

[untested]
min_lines = 10             # don't flag code changes smaller than this
ignore = [                 # code that never needs a test change
  # "scripts/",
  # "migrations/",
]
test_paths = [             # extra files that count as tests; they cover the whole repo
  # "e2e/",
  # "**/*.it.ts",
]
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_empty_file_gives_defaults() {
        assert_eq!(Config::parse("").unwrap(), Config::default());
        let dir = std::env::temp_dir().join(format!("verdict-cfg-none-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(load(&dir), (Config::default(), None));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn template_parses_to_the_defaults() {
        assert_eq!(Config::parse(TEMPLATE).unwrap(), Config::default());
    }

    #[test]
    fn partial_file_keeps_other_defaults() {
        let c = Config::parse("[untested]\nmin_lines = 25\n[checks]\nco_change = false\n").unwrap();
        assert_eq!(c.untested.min_lines, 25);
        assert!(!c.checks.co_change && c.checks.untested);
        assert_eq!(c.co_change, CoChange::default());
    }

    #[test]
    fn mistakes_are_explained_not_fatal() {
        assert!(Config::parse("[checks]\nuntestd = false\n").unwrap_err().contains("untestd"));
        assert!(Config::parse("[co_change]\nmin_confidence = 2.0\n").is_err());
        assert!(Config::parse("[untested]\nmin_lines = \"ten\"\n").is_err());

        let dir = std::env::temp_dir().join(format!("verdict-cfg-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(FILE_NAME), "[checks\n").unwrap();
        let (config, warning) = load(&dir);
        assert_eq!(config, Config::default());
        assert!(warning.unwrap().contains("defaults apply"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn globs_follow_gitignore_habits() {
        assert!(glob_match("vendor/", "vendor/a/b.go"));
        assert!(glob_match("vendor/**", "vendor/a/b.go"));
        assert!(glob_match("vendor", "vendor/a/b.go"));
        assert!(glob_match("vendor", "lib/vendor/x.go"), "a bare name matches at any depth");
        assert!(!glob_match("vendor/", "src/vendors.go"));
        assert!(glob_match("*.gen.go", "pkg/api/types.gen.go"));
        assert!(!glob_match("*.gen.go", "pkg/api/types.go"));
        assert!(glob_match("src/*.rs", "src/main.rs"));
        assert!(!glob_match("src/*.rs", "src/a/main.rs"));
        assert!(glob_match("**/*.it.ts", "web/checkout/pay.it.ts"));
        assert!(glob_match("/migrations/", "migrations/001.sql"));
        assert!(glob_match("db/migrate", "db/migrate/2026_x.rb"));
        assert!(glob_match("file?.rs", "src/file1.rs"));
        assert!(!glob_match("", "anything"));
    }
}
