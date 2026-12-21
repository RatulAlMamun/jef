# Design

## Context

See proposal.md for the motivation and specs/branch-status/spec.md for the output contract.

- `jef which` takes no options. It runs one `git` call per repository (the branch label) through the parallel runner and prints a banner and a borderless table (`src/commands/which.rs`, `src/ui/table.rs`). `Command::Which` in `src/cli.rs` is a unit variant.
- No global or `which` option uses `-s`, so `-s` is free for the new option.
- `jef status` already computes everything the dashboard needs (current branch, position against `origin/<branch>`, changes from `git status --porcelain`, operation in progress), but as private functions that return display strings (`src/commands/status.rs`).
- `src/ui/table.rs` renders only borderless tables; `jef find` draws its own bordered ASCII table.
- `src/ui/color.rs` decides colour once at startup from the terminal, `NO_COLOR`, `TERM=dumb` and `--no-color`, using a pure `decide` function that is unit tested.

## Goals / Non-Goals

**Goals:**
- Compute the per-repository state once, in code shared by `status` and `which`, as typed values rather than display strings.
- Make Unicode vs ASCII a single decision made at startup, testable without a terminal.

**Non-Goals:**
- Changing the default `jef which` output or the code path that prints it.
- Changing the `jef status` output, or its columns, or its string wording.
- Terminal-width handling.

## Decisions

**0. An opt-in flag, the old output stays the default.** `Command::Which` becomes `Which(WhichArgs)` with `WhichArgs { status: bool }`, declared as `-s` / `--status`. `which::run` takes the args: without the flag it runs the existing code unchanged (banner, borderless `Repository  Branch` table, one git call per repository); with it, it runs the dashboard path. The two paths share only the workspace resolution and the parallel runner. *Alternative:* a separate subcommand (for example `jef dashboard`); rejected, as the user asked for a `which` option and the dashboard is another view of the same data. *Alternative:* make the dashboard the default behind a `--plain` flag; rejected, as it would change existing output. Note that `jef which --status` and `jef status` are different outputs (the first is the summary dashboard, the second the detailed table); the help text of the flag says so.
**1. Shared state module with typed values.** A new module (for example `src/repo_state.rs`) exposes `Changes { conflicted, changed, untracked }`, `Sync { UpToDate, Ahead(n), Behind(n), Diverged(a, b), NoUpstream, Detached }` and `Operation`, plus functions that read them from a `Git`. `status.rs` turns them into its existing strings; `which.rs` turns them into dashboard cells. *Alternative:* make the `status.rs` helpers `pub(crate)` and parse their strings in `which`. Rejected: it couples `which` to `status` wording and would break when either changes.

**2. One status class per repository.** A function maps `Changes` and `Operation` to `Conflict | Modified | Untracked | Clean` (first match wins, as the spec orders them). The summary counts are derived from these classes with Conflict counted as Modified, so Clean + Modified + Untracked equals `Projects` by construction. *Alternative:* count Modified and Untracked independently; rejected by the user in favour of one bucket per repository.

**3. Bordered renderer as its own module.** A new `src/ui/boxtable.rs` renders a header and rows with a `Charset` (`Unicode` or `Ascii`) that supplies the corner, line and junction characters. It reuses `Cell` (styled spans, character-width measurement) from `table.rs`, pads on plain text and paints after padding, like the existing table. *Alternative:* add a border mode to `Table`; rejected to keep the borderless layout used by `status` untouched. `find`'s table is left alone (out of scope).

**4. Unicode detection is a pure function.** `ui::charset::decide(env…) -> Charset`, mirroring `color::decide`, takes the relevant environment values (`LC_ALL`, `LC_CTYPE`, `LANG`, `TERM`, `WT_SESSION`, `TERM_PROGRAM`) and the platform. Unix: the first non-empty of `LC_ALL`, `LC_CTYPE`, `LANG` must contain `utf-8` or `utf8` (case-insensitive), and `TERM` must not be `dumb` or `linux`. Windows: Unicode only when `WT_SESSION` or `TERM_PROGRAM` is set. It is read once at startup next to `color::init` and stored in an atomic, as colour is. *Alternative:* a `--ascii` flag or env override; left out of scope, but the pure function makes adding one trivial. *Alternative:* always Unicode; rejected: the user asked for a text fallback when Unicode is a problem.

**5. Cells carry the words, the charset picks the symbol.** A status cell is a symbol (Unicode only) plus a word; in ASCII mode the symbol is dropped, so the column keeps the same words. SYNC arrows become `Ahead N` and `Behind M` in ASCII mode. Colour (green Clean, yellow Modified/Untracked/ahead/behind, red Conflict) applies in both forms when colour is on.

**6. No network, same calls as `status` minus stashes.** Per repository: current branch, `refs/remotes/origin/<branch>` check and ahead/behind, `status --porcelain`, and the in-progress checks. The parallel runner already handles ordering. The stash count is not read.

## Risks / Trade-offs

- [Terminal supports UTF-8 but the environment says otherwise, or the reverse] → The fallback is plain readable text, and the detection is conservative. A future override can be added behind the pure function.
- [Ambiguous-width characters (`✓ ✗ ↑ ↓`) rendering wide in some CJK-locale terminals, misaligning the box] → Only narrow symbols are used (no emoji); alignment is tested on plain text widths.
- [Windows consoles without `WT_SESSION` or `TERM_PROGRAM` get the ASCII form even if they could show Unicode] → Acceptable; the ASCII form is complete.
- [`which --status` is slower than plain `which`, with about three git calls per repository instead of one] → Only with the flag; run through the parallel runner, no network.
- [`jef which --status` is easily confused with `jef status`] → The help text names the difference, and the README shows both.
