# `verdict` — Mapped Vision, Design Elements, Strategy & Build Guide

## 1. Mapped Vision
Coding agents dramatically lower the cost of generating code, which shifts the primary engineering bottleneck from *writing syntax* to **verifying intent, preserving blast-radius awareness, and protecting human attention**.

Rather than introducing another AI dashboard, heavyweight platform, or noisy linter, `verdict` is a **fast, deterministic, zero-friction Rust utility** that sits quietly underneath daily engineering workflows—especially inside Claude Code sessions and multi-worktree setups.

**The North Star:** Stay silent when work is routine, and point directly at high-signal blind spots when something actually matters—freeing cognitive energy for architecture, edge cases, and real design decisions.

---

## 2. Design Elements & Strategy

### A. Anti-Complexity & Zero-Friction Posture
- **Silent by default:** No output or ceremony when no meaningful risk or blind spot is detected.
- **Zero-config start:** Works out of the box using Git primitives (`git diff`, `git log`, `git worktree`) without requiring heavy upfront configuration.
- **No workflow hijacking:** Engineers keep their existing editor, terminal, test runner, and Claude Code habits; `verdict` runs via CLI or lifecycle hooks (`PostToolBatch`, and `SessionStart` after compaction).

### B. Strict Ground Truth vs. Prose
- **Deterministic primitives first:** Facts come from Git history, worktree state, diff hunks, and explicit rules—never from guessing or pretending an LLM "knows" what passed.
- **Honest boundaries:** Clearly distinguish what was observed from what was not checked or remains unverified.
- **High signal-to-noise bar:** A check that cries wolf frequently destroys trust. Thresholds (such as minimum co-change frequency) filter out one-off noise.

### C. What Earns Trust from Sophisticated Engineers
1. **Cross-Worktree Collision Awareness:** Detects when a file this worktree has changed is also changed in a sibling worktree, comparing both sides from where their branches diverged (committed, uncommitted and untracked work), so overlaps stay visible after an agent commits.
2. **Historical Co-Change Coupling:** Mines `git log` history to surface related files outside the current diff that historically change together with edited files.
3. **Hunk-Scoped Granularity:** Parses `@@` hunk line ranges so analysis stays anchored to actual modified lines rather than treating every touched file uniformly.
4. **Verification Gap Signalling:** Flags each changed code file that no test change in the diff could cover: a test in the part of the tree the code lives in (`activerecord/test/` covers `activerecord/`, a root `tests/` covers everything), a test about the same file in the same language, or inline tests in the file itself. See `CALIBRATION.md` for how this behaves on large open-source projects. Only source-code extensions are judged; docs, config, styles and lockfiles are ignored.
5. **Post-Compaction State Recovery (`post-compact`):** Emits a compact state brief after context compaction so neither the agent nor the engineer loses track of active overlaps, co-change neighbors, or untested changes.

### D. Phased Build & Validation Strategy
1. **Phase 1 (Current Prototype):** Deterministic Rust core with unit tests (`cargo test`), worktree collision parsing, co-change analysis, diff hunk parsing, untested-file flagging, and `post-compact` / `--json` output.
2. **Phase 2 (Real-Repo Calibration):** Run against real repositories and multi-worktree sessions; tune thresholds and ignore rules where false positives appear.
3. **Phase 3 (Deeper Provenance):** Add symbol/contract boundary checks, real test-execution/coverage provenance tied to changed hunks, and live testing of the Claude Code hooks (`PostToolBatch`, `SessionStart` on compaction, possibly `Stop`).

---

## 3. Code & Project Layout for Building

```text
verdict/
├── Cargo.toml
├── VISION_AND_STRATEGY.md
├── .claude/
│   └── hooks/
│       └── settings.example.json
└── src/
    └── main.rs
```

### Build & Test Commands
```bash
cd verdict
cargo test
cargo build --release
./target/release/verdict check
./target/release/verdict post-compact
./target/release/verdict check --json
```

### Claude Code Hook Integration (`.claude/hooks/settings.example.json`)
Install verdict (see README.md), then run:

```bash
verdict install-hook            # all projects: ~/.claude/settings.json
verdict install-hook --project  # this project only: .claude/settings.local.json
```

It merges verdict's hooks into the settings file, keeps everything else and its order, saves a backup, and can be undone with `verdict uninstall-hook`. The equivalent JSON is in `.claude/hooks/settings.example.json`.

`verdict hook` reads the hook's JSON on stdin and answers in the JSON form Claude Code passes to Claude (`hookSpecificOutput.additionalContext`). Plain printed text from these events does not reach Claude: on Claude Code 2.1.329 (9 Dec 2026), a hook printing plain text ran but Claude reported seeing nothing, while `verdict hook` reached Claude both after an edit and after `/compact`.

- **`PostToolBatch`** fires after every batch of tool calls. verdict only runs git when the batch could have changed files (Edit, Write, MultiEdit, NotebookEdit, Bash, PowerShell), and only tells Claude when the brief differs from the last one it reported in that session. A read-only batch, or a repeat of the same warning, stays silent.
- **`SessionStart` with matcher `compact`** fires right after compaction, and verdict always restates the current brief. `PostCompact` cannot pass text to Claude, so it is not used.
- verdict always exits 0 in hook mode. If it is not in a git repo, or anything fails, it says nothing rather than getting in the way.
