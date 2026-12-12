# Security

## Reporting a problem

Please report security problems privately, not in a public issue. On GitHub, open the repository's **Security** tab and choose **Report a vulnerability**.

Include what you found, how to reproduce it, and what an attacker could do with it. You'll get a reply within a week.

## What counts

verdict runs inside AI coding sessions and reads repositories that may not be trustworthy, so these matter most:

- **Text that reaches the AI agent.** verdict passes file and branch names to the agent. A crafted name that makes the agent follow instructions, or that breaks out of verdict's report, is a security problem.
- **Running anything a repository controls.** verdict should run only `git` itself and should never run hooks, scripts or programs from the repository it checks.
- **Changes to your settings.** `verdict install-hook` and `uninstall-hook` should change only verdict's own entries in Claude Code's or Codex's settings file, keep a backup, and never damage the file.
- **The install script.** `install.sh` should install only a download whose checksum matches the release's `SHA256SUMS`.

verdict makes no network requests of its own. If you find that it does, please report it.

## Supported versions

Only the latest release gets security fixes.
