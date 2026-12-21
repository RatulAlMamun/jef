# Proposal

## Why

`jef which` prints only a branch per repository. Users also want to see at a glance which repositories have local changes or are out of sync with origin, in a dashboard-style layout, without switching to `jef status`. The existing output must keep working as it is, and the dashboard must stay readable on terminals that cannot show Unicode.

## What Changes

- `jef which` keeps its current output: the `Target directory` and `Repositories` banner lines and the borderless `Repository  Branch` table.
- A new option, `jef which -s` or `jef which --status`, prints a dashboard instead:
  - a summary block: `Workspace`, `Projects`, `Clean`, `Modified`, `Untracked`;
  - a bordered table with the columns `PROJECT`, `BRANCH`, `STATUS`, `SYNC`;
  - a `Legend:` line.
- Each repository is counted in exactly one of Clean, Modified or Untracked (conflicts and an operation in progress count as Modified), so the three counts add up to `Projects`.
- STATUS is `Clean`, `Modified`, `Untracked` or `Conflict`; SYNC is `Up to date`, ahead, behind, both, `No upstream`, or `-` for a detached HEAD. On a Unicode-capable terminal these use the symbols `✓ ! ? ✗ ↑ ↓` (for example `↑ 2 ↓ 3`) and box-drawing borders.
- **Fallback:** when the terminal is not detected as Unicode-capable, the dashboard is printed in plain ASCII: `+ - |` borders, and words instead of symbols (`Ahead 2, Behind 3` instead of `↑ 2 ↓ 3`), so nothing unreadable is ever shown.
- `which` stays local with or without the option: no network access and no `-f/--fetch` option. SYNC uses the local `origin/<branch>` remote-tracking ref, as `jef status` does.
- Nothing is breaking: without `-s` the output is unchanged, and the default path keeps reading only the branch of each repository.
- The git status helpers private to `jef status` (origin position, change counts, operation in progress) are shared so both commands compute them the same way.

Affected commands: `jef which` (new `-s`/`--status` option). `jef status` keeps its output; only its internals are shared.

Out of scope:
- Changing the default output of `jef which`, or a configuration setting that makes the dashboard the default.
- Changing `jef status` output or any other command's output.
- A fetch option for `which`.
- A user-facing flag or environment variable to force ASCII or Unicode (detection is automatic).
- Making `jef find`'s existing `✔ ✘` table fall back to ASCII.
- Truncating or wrapping the table to the terminal width.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `branch-status`: `jef which` gains the `-s`/`--status` option that prints the dashboard (summary counts, bordered table with STATUS and SYNC, legend) in a Unicode or ASCII rendering. The existing branch table requirement is unchanged and stays the default.

`target-discovery` is unchanged: its rules that piped `which` output has no escape sequences, that `which` prints no `Summary:` line and that `which --bogus` is a usage error still hold.

## Impact

- Code: `src/cli.rs` (`Which` takes an argument struct), `src/commands/which.rs` (the existing output kept as the default, the dashboard added behind the option), `src/commands/status.rs` (helpers moved out), a new shared git-status module, a new bordered table renderer plus Unicode detection in `src/ui/`.
- Tests: the default-output tests of `tests/which.rs` and `tests/cli.rs` stay as they were; new tests cover `--status` and `-s`; unit tests for the renderer and the detection.
- Docs: the `which` section of `README.md`, `CHANGELOG.md`, `skills/jef/SKILL.md`, the site's command list, and the demo GIF if it shows `which`.
- No new dependencies expected; locale and terminal detection use environment variables.
