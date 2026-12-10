# How verdict behaves on real projects

Measured 9 December 2026 by replaying the most recent 1,000 non-merge commits of seven large open-source repositories. Commits touching more than 30 files are left out, because they are rarely a single developer's change.

| Repository | Language | History used |
|---|---|---|
| facebook/react | JavaScript, Rust | 1,500 most recent commits |
| microsoft/vscode | TypeScript | 1,500 most recent commits |
| django/django | Python | 1,500 most recent commits |
| rails/rails | Ruby | full (94,655 commits) |
| kubernetes/kubernetes | Go | full (144,173 commits) |
| rust-lang/rust | Rust | full (333,005 commits) |
| Homebrew/brew | Ruby | full (54,493 commits) |

To reproduce on any repository:

```bash
VERDICT_CALIBRATE_REPO=/path/to/repo VERDICT_CALIBRATE_SAMPLES=1000 \
  cargo test --release calibrate -- --ignored --nocapture
```

## 1. "You may have forgotten this file" (co-change)

**Method.** For each commit, verdict sees one of its files as if a developer had edited only that file so far, plus the 200 commits before it as history. A hint is counted as right when the file it names really was changed in that same commit. This undercounts usefulness: a hint about a file that should have changed but didn't is counted as wrong.

| Repository | Hints right (before → after tuning) | Hints shown (before → after) |
|---|---|---|
| react | 52% → **75%** | 4,924 → 2,732 |
| django | 37% → **70%** | 795 → 279 |
| kubernetes | 55% → **68%** | 3,490 → 1,657 |
| Homebrew | 43% → **64%** | 3,345 → 1,786 |
| rust | 52% → **58%** | 367 → 257 |
| vscode | 50% → **57%** | 2,746 → 1,378 |
| rails | 38% → **52%** | 1,479 → 633 |

Tuning (commit `2394547`): a file must have changed with yours in at least half of your file's recent commits (and at least 3 times), commits over 30 files are ignored, and lockfiles, changelogs and generated or vendored files are never suggested. Every repository improved, and verdict now shows roughly half as many hints.

## 2. "Changed code without a matching test change"

**Method.** Each commit is checked as a finished change. The floor is the share of code commits with no test file anywhere in them, which is the most any test rule should flag. verdict cannot see inline tests (Rust `#[test]`) in this replay, because only file names were downloaded; the real tool reads them from the diff.

| Repository | Per-file rule (first version) | Area rule (now) | Floor: no test anywhere |
|---|---|---|---|
| django | 89% | **23%** | 22% |
| Homebrew | 49%¹ | **13%** | 12% |
| rails | 79% | **38%** | 33% |
| kubernetes | 54% | **35%** | 23% |
| vscode | 77% | **37%** | 9% |
| react | 100% | **79%** | 47% |
| rust | not measured | **67%** | 60% |

¹ Measured on 300 commits.

The first version expected a test named after each file (`query.py` → `test_query.py`). Real teams name tests by behaviour and keep them in a `tests/`, `test/` or `__tests__` folder beside the code, so that version flagged almost everything. Now a test covers the code in the part of the tree it sits beside: `activerecord/test/` covers `activerecord/`, `src/__tests__/` covers `src/`, and a root `tests/` covers the whole repository. Where verdict is still above the floor (React, VS Code), most of the flagged commits changed two components but added tests for only one.

### Small changes are not flagged

A code file is only flagged as untested when at least 10 non-blank lines of it changed (added plus removed). A typo fix or a one-line tweak rarely needs a new test. Choosing the threshold needs line counts, so it was measured on repositories with full file contents on hand: Homebrew, and five of our own projects.

| Repository | Code commits | Flagged at 1+ lines | 5+ | **10+** | 20+ | 40+ |
|---|---|---|---|---|---|---|
| Homebrew | 728 | 13% | 7% | **4%** | 2% | 1% |
| CortexUpdated | 24 | 92% | 92% | **88%** | 83% | 71% |
| arbiter | 18 | 83% | 83% | **83%** | 83% | 83% |
| Yad | 6 | 100% | 67% | **67%** | 67% | 33% |
| ledgerline | 13 | 15% | 15% | **15%** | 15% | 8% |
| bijou-github | 24 | 12% | 12% | **4%** | 0% | 0% |

On a well-tested project (Homebrew) the threshold removes two thirds of the flags, because most of them were tiny tweaks. On projects that ship large changes without tests, flags barely move: that is the signal verdict is for. Run with `VERDICT_CALIBRATE_LINES=1` to see this table for a repository with full history.

The section 2 and 3 numbers for the open-source repositories were measured before this threshold and are upper bounds: only file names were downloaded for those, so line counts were not available.

## 3. How often verdict speaks up

Share of finished commits on which verdict would have said anything:

| django | Homebrew | kubernetes | rails | vscode | rust | react |
|---|---|---|---|---|---|---|
| 18% | 30% | 39% | 40% | 44% | 50% | 76% |

## What this means

- **Co-change is the strongest signal.** It is right more often than not in every repository, and on React and Django about three times in four.
- **The test check now reflects how teams really work**, but it is only as quiet as the team's habits. On projects where many commits ship without tests (React, Rust), it will speak up on most code changes. In Claude Code, verdict tells Claude each finding once per session, which limits the repetition.
- **Small changes no longer trip the test check.** On Homebrew this cut untested flags from 13% to 4% of code commits, while projects that ship big untested changes are still flagged.
- **Next:** let teams turn off a check per repository, and measure the threshold on more large projects (this needs their file contents, which are much larger downloads).
