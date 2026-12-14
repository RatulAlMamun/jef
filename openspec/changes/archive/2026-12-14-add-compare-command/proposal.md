## Why

Reviewing a feature that spans several services means opening the git host's compare page for each repository by hand.

## What Changes

- New command `jef compare <branch> [base] [-n]`: for every repository whose origin has both branches, open a browser tab with the host's compare page showing the changes in `<branch>` against `base`. `-n` prints the URLs instead of opening them.
- `base` defaults to `default_branch` from the config, else each repository's origin HEAD branch, else `main` if origin has it, else `master`.
- The host type (GitHub, GitLab, Bitbucket) is guessed from the origin's host name; a new optional `[forges]` config table names it for other hosts, such as a self-hosted GitLab.
- `JEF_BROWSER` names a program to open URLs with instead of the system default.

## Impact

- Specs: new `branch-compare`; `target-discovery` (the `forges` key and the default job count).
- Files: `src/cli.rs`, `src/commands/compare.rs`, `src/forge.rs`, `src/ui/browser.rs`, `src/config.rs`, `tests/compare.rs`, README, CHANGELOG, `skills/jef/SKILL.md`, `config.example.toml`.
