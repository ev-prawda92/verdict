<div align="center">

# verdict

**Catch what your AI coding agent missed, before it ships.**

[![CI](https://github.com/ev-prawda92/verdict/actions/workflows/ci.yml/badge.svg)](https://github.com/ev-prawda92/verdict/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ev-prawda92/verdict)](https://github.com/ev-prawda92/verdict/releases)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Works with Claude Code | Codex](https://img.shields.io/badge/works%20with-Claude%20Code%20%7C%20Codex-8A63D2)](#use-it-with-claude-code)

</div>

AI agents write code fast, and miss the same things people do: the other file that always changes with this one, the test nobody updated, the second session editing the same file in another worktree. **verdict notices, and tells the agent while it can still fix it.**

It stays silent when a change looks routine, and speaks up when:

- a file you changed is **also being changed in another worktree or branch**, before the two collide;
- a file that **usually changes together with yours** hasn't been touched;
- **code changed with no test change** that could cover it.

```text
Worktree overlaps:
  - src/billing.rs also changed in ../repo-discounts (feat/discounts)
Historical co-change neighbors not in diff:
  - src/api/handler.rs -> src/api/schema.rs (changed together in 4 of 5 commits)
Changed code without a matching test change:
  - src/billing.rs
```

<!-- Demo GIF goes here: two agent sessions edit the same file and verdict flags the overlap. -->

**Private by design.** verdict reads only your local git history. Your code never leaves your computer, and verdict makes no network requests. It's a single small binary with no runtime to install.

**Tested on real history.** Replayed against 7,000 commits from React, VS Code, Django, Rails, Kubernetes, Rust and Homebrew, its "this file usually changes too" hints were right 52–75% of the time. See [How well it works](#how-well-it-works).

## Install

**macOS and Linux:**

```bash
curl -fsSL https://github.com/ev-prawda92/verdict/releases/latest/download/install.sh | sh
```

The script downloads the right build for your computer, checks its checksum, and puts `verdict` in `~/.local/bin`. It changes nothing else.

**Windows:** download `verdict-x86_64-pc-windows-msvc.zip` from [Releases](https://github.com/ev-prawda92/verdict/releases) and put `verdict.exe` somewhere on your PATH.

**From source** (needs Rust):

```bash
cargo install --git https://github.com/ev-prawda92/verdict
```

## Use it with Claude Code

```bash
verdict install-hook
```

This adds verdict to `~/.claude/settings.json` for all your projects (use `--project` for just the current one, `--dry-run` to see the change first). It keeps everything else in the file and saves a backup next to it. New Claude Code sessions will then hear from verdict:

- **after Claude edits files**, but only when verdict has something new to say. Reads, searches and repeated warnings stay silent;
- **after the conversation is compacted**, verdict restates the current state so nothing is forgotten.

verdict never blocks Claude and never fails a session. Remove it with `verdict uninstall-hook`.

## Use it with Codex

```bash
verdict install-hook --agent codex
```

This adds verdict to `~/.codex/hooks.json` (or `$CODEX_HOME/hooks.json`; use `--project` for `.codex/hooks.json` in the current project). Codex runs a new hook only after you trust it, so **start Codex, type `/hooks`, and trust verdict's two hooks**. After that, Codex hears from verdict after it edits files or runs shell commands, but only when verdict has something new to say, and again after the conversation is compacted.

verdict never blocks Codex or replaces a tool's result. Remove it with `verdict uninstall-hook --agent codex`.

## Use it yourself

```bash
verdict            # check the current changes
verdict --json     # the full report, for scripts and tools
```

## Settings

Every setting is optional. To tune verdict for a repository, run `verdict init`. It writes a `.verdict.toml` with every setting explained. Commit it so your team shares it.

```toml
ignore = ["vendor/", "*.gen.go"]   # never look at these

[checks]
co_change = true
untested = true
worktree_overlaps = true

[untested]
min_lines = 10                     # ignore smaller code changes
ignore = ["scripts/"]              # code that never needs a test change
test_paths = ["e2e/"]              # extra files that count as tests
```

If the file has a mistake, verdict says what's wrong and uses its defaults.

## How well it works

We replayed the last 1,000 commits of React, VS Code, Django, Rails, Kubernetes, Rust and Homebrew. "You probably need to change this file too" hints named a file that really changed in the same commit **52–75% of the time**. Results, method and how to rerun it on your own repository are in [CALIBRATION.md](CALIBRATION.md).

## Commands

| Command | What it does |
|---|---|
| `verdict` / `verdict check` | Report on the current changes (silent if nothing stands out) |
| `verdict install-hook` | Add verdict to Claude Code (`--agent codex` for Codex; `--project`, `--dry-run`) |
| `verdict uninstall-hook` | Remove it again |
| `verdict init` | Write a `.verdict.toml` with every setting explained |
| `verdict hook` | Hook mode, used by Claude Code and Codex (reads the hook's JSON on stdin) |
| `verdict post-compact` | The report, headed as a brief for after compaction |

## Other AI coding agents

The checks only read git, so `verdict check` works with any agent or none: run it yourself, or from your agent's own hook or rules. One-command setup covers Claude Code and Codex today; more agents are planned.

## Contributing

Bug reports, false alarms and ideas are all welcome. A false alarm with the file names involved is one of the most useful things you can send. See [CONTRIBUTING.md](CONTRIBUTING.md). To report a security problem, see [SECURITY.md](SECURITY.md).

## License

verdict is available under either the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your option.

Unless you say otherwise, any contribution you submit for inclusion in verdict is dual-licensed the same way, with no additional terms or conditions.
