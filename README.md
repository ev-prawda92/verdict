# verdict

**verdict tells you, and your AI coding agent, what a change might have missed.** It stays silent when a change looks routine, and speaks up when:

- a file you changed is **also being changed in another worktree or branch**, before the two collide;
- a file that **usually changes together with yours** hasn't been touched;
- **code changed with no test change** that could cover it.

It reads only your local git history. Your code never leaves your computer, and verdict makes no network requests.

```text
Worktree overlaps:
  - src/billing.rs also changed in ../repo-discounts (feat/discounts)
Historical co-change neighbors not in diff:
  - src/api/handler.rs -> src/api/schema.rs (changed together in 4 of 5 commits)
Changed code without a matching test change:
  - src/billing.rs
```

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
| `verdict install-hook` | Add verdict to Claude Code (`--project`, `--dry-run`) |
| `verdict uninstall-hook` | Remove it again |
| `verdict init` | Write a `.verdict.toml` with every setting explained |
| `verdict hook` | Hook mode, used by Claude Code (reads the hook's JSON on stdin) |
| `verdict post-compact` | The report, headed as a brief for after compaction |
