# Contributing to verdict

Thanks for helping. verdict only earns its place if it speaks up rarely and is right when it does, so reports about its behaviour on real repositories are as valuable as code.

## The most useful things to send

- **A false alarm.** verdict flagged something that didn't matter. Say which check it was, the file names involved, and why it was noise.
- **A miss.** A change went wrong in a way verdict could have seen from git (a forgotten neighbouring file, a collision between worktrees). Describe what happened.
- **A crash or confusing message.** Include the command, the output, your operating system, and `verdict --version`.

Please don't paste private code. File names and a description are almost always enough.

## Building and testing

You need [Rust](https://rustup.rs) (stable) and git.

```bash
cargo build
cargo test
```

The tests build small throwaway git repositories, so they need `git` on your PATH and a git identity (`git config --global user.name` and `user.email`).

To measure a change against a real repository's history, see [CALIBRATION.md](CALIBRATION.md):

```bash
VERDICT_CALIBRATE_REPO=/path/to/repo cargo test --release calibrate -- --ignored --nocapture
```

## Changing what verdict reports

Any change that makes verdict speak up more often should come with calibration numbers from at least two real repositories, before and after. Quiet and right beats thorough and noisy.

## Pull requests

- Keep each pull request to one change, with a test for new behaviour.
- `cargo test` must pass, and `cargo build` must have no warnings.
- Messages verdict prints are read by people and by AI agents. Keep them short, plain and factual.

## License

Unless you say otherwise, any contribution you submit for inclusion in verdict is dual-licensed under the MIT License and the Apache License 2.0, with no additional terms or conditions.
