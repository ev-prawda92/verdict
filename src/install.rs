//! `verdict install-hook` / `uninstall-hook`: add or remove verdict's Claude Code hooks
//! in a settings file without disturbing anything else in it.

use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// The hook events verdict listens to, with their matchers.
const EVENTS: &[(&str, Option<&str>)] = &[("PostToolBatch", None), ("SessionStart", Some("compact"))];

/// Whether a hook command is one of verdict's (any install path, quoted or not).
fn is_verdict_hook(command: &str) -> bool {
    let mut words = command.split_whitespace();
    let program = words.next().unwrap_or("").trim_matches('"').trim_matches('\'');
    let name = program.rsplit(['/', '\\']).next().unwrap_or("");
    let name = name.strip_suffix(".exe").unwrap_or(name);
    name == "verdict" && words.next() == Some("hook") && words.next().is_none()
        || command.trim_end().ends_with("verdict\" hook")
        || command.trim_end().ends_with("verdict.exe\" hook")
}

/// The command line that runs `exe` in hook mode, quoted if the path needs it.
pub fn hook_command(exe: &Path) -> String {
    let path = exe.to_string_lossy();
    if path.chars().all(|c| c.is_ascii_alphanumeric() || "/\\._-:".contains(c)) {
        format!("{path} hook")
    } else {
        format!("\"{}\" hook", path.replace('"', "\\\""))
    }
}

fn verdict_entry(command: &str) -> Value {
    json!({ "type": "command", "command": command, "timeout": 30 })
}

fn object_at<'a>(value: &'a mut Value, key: &str, what: &str) -> Result<&'a mut Map<String, Value>, String> {
    let obj = value
        .as_object_mut()
        .ok_or_else(|| format!("{what} is not a JSON object, so verdict left it alone"))?;
    let entry = obj.entry(key.to_string()).or_insert_with(|| json!({}));
    entry
        .as_object_mut()
        .ok_or_else(|| format!("\"{key}\" in {what} is not a JSON object, so verdict left it alone"))
}

/// Removes every verdict hook, dropping groups and events left empty.
/// Returns whether anything was removed.
pub fn remove_hooks(settings: &mut Value) -> bool {
    let Some(hooks) = settings.get_mut("hooks").and_then(Value::as_object_mut) else {
        return false;
    };
    let mut removed = false;
    for (_, groups) in hooks.iter_mut() {
        let Some(groups) = groups.as_array_mut() else { continue };
        for group in groups.iter_mut() {
            if let Some(list) = group.get_mut("hooks").and_then(Value::as_array_mut) {
                let before = list.len();
                list.retain(|h| !h["command"].as_str().is_some_and(is_verdict_hook));
                removed |= list.len() != before;
            }
        }
        groups.retain(|g| g.get("hooks").and_then(Value::as_array).map_or(true, |l| !l.is_empty()));
    }
    hooks.retain(|_, groups| groups.as_array().map_or(true, |g| !g.is_empty()));
    if hooks.is_empty() {
        if let Some(obj) = settings.as_object_mut() {
            obj.remove("hooks");
        }
    }
    removed
}

/// Adds verdict's hooks (replacing any older verdict hooks, e.g. from another path).
/// Returns whether the settings changed.
pub fn add_hooks(settings: &mut Value, command: &str) -> Result<bool, String> {
    let before = settings.clone();
    // Check the shape before changing anything.
    if let Some(hooks) = settings.get("hooks") {
        let hooks = hooks
            .as_object()
            .ok_or("\"hooks\" in the settings is not a JSON object, so verdict left it alone")?;
        for (event, _) in EVENTS {
            if hooks.get(*event).is_some_and(|v| !v.is_array()) {
                return Err(format!("hooks.{event} in the settings is not a list, so verdict left it alone"));
            }
        }
    }
    remove_hooks(settings);
    let hooks = object_at(settings, "hooks", "the settings")?;
    for (event, matcher) in EVENTS {
        let groups = hooks.entry(event.to_string()).or_insert_with(|| json!([]));
        let mut group = json!({ "hooks": [verdict_entry(command)] });
        if let Some(m) = matcher {
            group = json!({ "matcher": m, "hooks": [verdict_entry(command)] });
        }
        groups.as_array_mut().expect("checked above").push(group);
    }
    Ok(*settings != before)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// `~/.claude/settings.json`: every project, for this person.
    User,
    /// `<repo>/.claude/settings.local.json`: this project, for this person (not committed).
    Project,
}

pub fn settings_path(scope: Scope, home: &Path, project_root: &Path) -> PathBuf {
    match scope {
        Scope::User => home.join(".claude").join("settings.json"),
        Scope::Project => project_root.join(".claude").join("settings.local.json"),
    }
}

fn read_settings(path: &Path) -> Result<Value, String> {
    match std::fs::read_to_string(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(format!("could not read {}: {e}", path.display())),
        Ok(text) if text.trim().is_empty() => Ok(json!({})),
        Ok(text) => serde_json::from_str(&text).map_err(|e| {
            format!("{} is not valid JSON ({e}); fix it first, verdict did not change it", path.display())
        }),
    }
}

/// Writes next to the target, keeps a backup of the old file, then swaps it in.
fn write_settings(path: &Path, settings: &Value) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())? + "\n";
    if path.exists() {
        let backup = path.with_extension("json.verdict-backup");
        std::fs::copy(path, &backup).map_err(|e| format!("could not back up {}: {e}", path.display()))?;
    }
    let tmp = path.with_extension("json.verdict-tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("could not replace {}: {e}", path.display()))
}

/// Installs or removes the hooks in `path`. Returns a sentence for the person.
pub fn run(path: &Path, install: bool, command: &str, dry_run: bool) -> Result<String, String> {
    let mut settings = read_settings(path)?;
    let changed = if install {
        add_hooks(&mut settings, command)?
    } else {
        remove_hooks(&mut settings)
    };
    let where_ = path.display();
    if dry_run {
        let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
        return Ok(format!("Dry run, nothing written. {where_} would become:\n{text}"));
    }
    if !changed {
        return Ok(if install {
            format!("verdict is already installed in {where_}.")
        } else {
            format!("verdict was not installed in {where_}; nothing to remove.")
        });
    }
    write_settings(path, &settings)?;
    Ok(if install {
        format!(
            "Installed verdict in {where_}.\nNew Claude Code sessions will hear from verdict after file edits and after compaction.\nUndo with: verdict uninstall-hook"
        )
    } else {
        format!("Removed verdict from {where_}.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CMD: &str = "/usr/local/bin/verdict hook";

    #[test]
    fn adds_both_hooks_to_empty_settings() {
        let mut s = json!({});
        assert!(add_hooks(&mut s, CMD).unwrap());
        assert_eq!(s["hooks"]["PostToolBatch"][0]["hooks"][0]["command"], CMD);
        assert_eq!(s["hooks"]["SessionStart"][0]["matcher"], "compact");
        assert_eq!(s["hooks"]["SessionStart"][0]["hooks"][0]["command"], CMD);
    }

    #[test]
    fn installing_twice_changes_nothing() {
        let mut s = json!({});
        add_hooks(&mut s, CMD).unwrap();
        assert!(!add_hooks(&mut s, CMD).unwrap());
        assert_eq!(s["hooks"]["PostToolBatch"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn keeps_everything_else_and_its_order() {
        let mut s: Value = serde_json::from_str(
            r#"{"model":"opus","hooks":{"PostToolUse":[{"matcher":"Edit","hooks":[{"type":"command","command":"prettier --write"}]}],
                "PostToolBatch":[{"hooks":[{"type":"command","command":"my-linter"}]}]},"zeta":1}"#,
        )
        .unwrap();
        add_hooks(&mut s, CMD).unwrap();
        let keys: Vec<&String> = s.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["model", "hooks", "zeta"], "key order is preserved");
        assert_eq!(s["hooks"]["PostToolUse"][0]["hooks"][0]["command"], "prettier --write");
        assert_eq!(s["hooks"]["PostToolBatch"][0]["hooks"][0]["command"], "my-linter");
        assert_eq!(s["hooks"]["PostToolBatch"][1]["hooks"][0]["command"], CMD);

        assert!(remove_hooks(&mut s));
        assert_eq!(s["hooks"]["PostToolBatch"].as_array().unwrap().len(), 1);
        assert!(s["hooks"].get("SessionStart").is_none(), "empty events are tidied away");
        assert_eq!(s["hooks"]["PostToolUse"][0]["hooks"][0]["command"], "prettier --write");
    }

    #[test]
    fn reinstalling_from_a_new_path_replaces_the_old_one() {
        let mut s = json!({});
        add_hooks(&mut s, "/old/place/verdict hook").unwrap();
        add_hooks(&mut s, "\"/Users/a b/bin/verdict\" hook").unwrap();
        let cmds: Vec<&str> = s["hooks"]["PostToolBatch"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["hooks"][0]["command"].as_str().unwrap())
            .collect();
        assert_eq!(cmds, ["\"/Users/a b/bin/verdict\" hook"]);
    }

    #[test]
    fn uninstall_leaves_no_trace_when_verdict_was_alone() {
        let mut s = json!({"model": "opus"});
        add_hooks(&mut s, CMD).unwrap();
        assert!(remove_hooks(&mut s));
        assert_eq!(s, json!({"model": "opus"}));
        assert!(!remove_hooks(&mut s));
    }

    #[test]
    fn refuses_settings_it_does_not_understand() {
        assert!(add_hooks(&mut json!({"hooks": []}), CMD).is_err());
        assert!(add_hooks(&mut json!({"hooks": {"PostToolBatch": {}}}), CMD).is_err());
        assert!(add_hooks(&mut json!([1, 2]), CMD).is_err());
    }

    #[test]
    fn recognises_only_verdict_commands() {
        assert!(is_verdict_hook("verdict hook"));
        assert!(is_verdict_hook("/x/y/verdict hook"));
        assert!(is_verdict_hook("C:\\tools\\verdict.exe hook"));
        assert!(is_verdict_hook("\"/Users/a b/verdict\" hook"));
        assert!(!is_verdict_hook("verdict check"));
        assert!(!is_verdict_hook("not-verdict hook"));
        assert!(!is_verdict_hook("my-verdict-wrapper hook"));
    }

    #[test]
    fn quotes_paths_that_need_it() {
        assert_eq!(hook_command(Path::new("/usr/local/bin/verdict")), "/usr/local/bin/verdict hook");
        assert_eq!(hook_command(Path::new("/Users/a b/verdict")), "\"/Users/a b/verdict\" hook");
    }

    #[test]
    fn run_writes_a_backup_and_is_reversible() {
        let dir = std::env::temp_dir().join(format!("verdict-install-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join(".claude").join("settings.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{\n  \"model\": \"opus\"\n}\n").unwrap();

        let dry = run(&path, true, CMD, true).unwrap();
        assert!(dry.contains("Dry run") && dry.contains(CMD));
        assert!(!std::fs::read_to_string(&path).unwrap().contains(CMD), "dry run writes nothing");

        assert!(run(&path, true, CMD, false).unwrap().starts_with("Installed"));
        assert!(std::fs::read_to_string(&path).unwrap().contains(CMD));
        assert!(path.with_extension("json.verdict-backup").exists());
        assert!(run(&path, true, CMD, false).unwrap().contains("already installed"));

        assert!(run(&path, false, CMD, false).unwrap().starts_with("Removed"));
        let back: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(back, json!({"model": "opus"}));

        std::fs::write(&path, "{ broken").unwrap();
        assert!(run(&path, true, CMD, false).unwrap_err().contains("not valid JSON"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken", "a broken file is never overwritten");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
