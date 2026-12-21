# Tasks

## 1. Shared repository state

- [x] 1.1 Add the shared state module (`Changes`, `Sync`, `Operation`, status class, readers over `Git`) and move the logic out of `src/commands/status.rs`; verify `cargo test --test status` still passes with unchanged output
- [x] 1.2 Unit-test the status class precedence (Conflict, Modified, Untracked, Clean) and the Sync values (up to date, ahead, behind, both, no upstream, detached); verify with `cargo test`

## 2. Rendering

- [x] 2.1 Add the Unicode/ASCII `Charset` decision as a pure function in `src/ui/` and call it once at startup next to `color::init`; verify unit tests cover UTF-8 and non-UTF-8 locales, `TERM=dumb` and `linux`, and the Windows variables
- [x] 2.2 Add the bordered table renderer (`src/ui/boxtable.rs`) with both charsets, reusing `Cell` and painting after padding; verify unit tests assert exact output for both charsets, with and without colour, and aligned widths

## 3. The `which` command

- [x] 3.1 Rewrite `src/commands/which.rs`: title and 60-character rule, summary counts (one class per repository, Conflict counted as Modified), bordered table with `PROJECT`, `BRANCH`, `STATUS`, `SYNC`, and the legend, with no banner and no network access; verify by running `jef which` against a fixture
- [x] 3.2 Rewrite `tests/which.rs` for the dashboard: clean, modified, untracked-only, modified plus untracked, merge in progress, ahead, behind, both, no upstream, detached HEAD, `-m` filter and skipped directories; verify the ASCII form with `LC_ALL=C` contains only ASCII characters and the Unicode form with `LANG=en_US.UTF-8`; run `cargo test --test which`

## 4. Documentation and checks

- [x] 4.1 Update the `which` section and command table of `README.md`, add a `CHANGELOG.md` entry marking the output change as breaking, and update `skills/jef/SKILL.md` (`jef which` row) and `docs/site/index.html` (command description); verify the README example matches the real output
- [x] 4.2 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate --specs --strict` and `openspec validate which-project-dashboard --strict`; verify all pass

## 5. The `--status` option

Groups 3 and 4 above made the dashboard the default of `jef which` and called that breaking; this group supersedes that: the default output returns to what it was and the dashboard moves behind `-s`/`--status`.

- [x] 5.1 Add `WhichArgs` with `-s`/`--status` to `src/cli.rs` and dispatch it; restore the original `which` output (banner and borderless `Repository  Branch` table, one git call per repository) as the default in `src/commands/which.rs` and run the dashboard only with the option; verify `jef which --help` lists `-s, --status` and the default output is byte for byte the output before this change
- [x] 5.2 Restore the default-output tests of `tests/which.rs` and `tests/cli.rs` as they were before this change, and run the dashboard tests with `--status`; add a test that `-s` and `--status` print the same, and one that `jef which` does not contain `JEF PROJECT MANAGER`; verify with `cargo test --test which --test cli`
- [x] 5.3 Update `README.md` (the `which` section shows both outputs and `jef which -s`; the command table row), `CHANGELOG.md` (an Added entry for `jef which -s`, replacing the Breaking entry), `skills/jef/SKILL.md` and `docs/site/index.html`; verify the README examples match the real output of `jef which` and `jef which -s`
- [x] 5.4 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (clear any injected `GIT_CONFIG_*` variables first), `openspec validate --specs --strict` and `openspec validate which-project-dashboard --strict`; verify all pass

## 6. No dashboard title

The dashboard no longer prints the `JEF PROJECT MANAGER` title or the rule under it; it starts with the workspace summary. This supersedes the title and rule in tasks 3.1 and 3.2.

- [x] 6.1 Remove the title and rule from the dashboard in `src/commands/which.rs` and update its unit tests; verify `jef which -s` starts with the `Workspace` line and `cargo test --lib which` passes
- [x] 6.2 Update `tests/which.rs` (the exact-output test and the check that plain `which` has no dashboard now use the summary and `Legend:` line), the `README.md` example, and the `CHANGELOG.md` entry; verify with `cargo test --test which` and that the README example matches the real output
- [x] 6.3 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (clear any injected `GIT_CONFIG_*` variables first), `openspec validate --specs --strict` and `openspec validate which-project-dashboard --strict`; verify all pass
