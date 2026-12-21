# branch-status Specification

## Purpose
Showing which branch each repository currently has checked out (`jef which`).

## Requirements

### Requirement: Current branch table
The system SHALL print a borderless table aligned to its content, with the header row `Repository  Branch` followed by one row per repository with its current branch. The target directory SHALL NOT be a row; the banner shows it.

#### Scenario: Listing
- **WHEN** `api` is on `main` and `web` is on `develop`
- **THEN** the output has the header `Repository  Branch`, then the rows `api` with `main` and `web` with `develop`, with no border characters

#### Scenario: Skipped and non-repo directories
- **WHEN** a child is listed in `skip_dirs` or is not a git repository
- **THEN** it does not appear in the table

### Requirement: Status dashboard option
`jef which -s` (long form `--status`) SHALL print the project dashboard instead of the branch table. It SHALL print no banner lines and no `Summary:` line, change nothing in any repository, and work with `-m`, `-d` and `-j` like `jef which` does. Without the option the output SHALL be the branch table, unchanged.

#### Scenario: Short form
- **WHEN** the user runs `jef which -s`
- **THEN** the output is identical to that of `jef which --status`

#### Scenario: Without the option
- **WHEN** the user runs `jef which`
- **THEN** the output is the `Target directory` and `Repositories` banner lines and the `Repository  Branch` table, and it contains no summary and no `Legend:` line

#### Scenario: Skipped and non-repo directories
- **WHEN** a child is listed in `skip_dirs` or is not a git repository
- **THEN** it does not appear in the dashboard table or in the counts

#### Scenario: Repository filter
- **WHEN** the user runs `jef which -s -m api`
- **THEN** only `api` is in the table and `Projects` is 1

### Requirement: Dashboard layout
The dashboard SHALL consist of the workspace summary, a bordered table with the columns `PROJECT`, `BRANCH`, `STATUS` and `SYNC` and one row per repository in the usual order, and a legend line. It SHALL NOT print a title.

#### Scenario: Listing
- **WHEN** `api` is on `main` and `web` is on `develop` and the user runs `jef which --status`
- **THEN** the output starts with the summary, then a table whose header is `PROJECT`, `BRANCH`, `STATUS`, `SYNC` with the rows `api`/`main` and `web`/`develop`, then the legend

#### Scenario: Detached HEAD
- **WHEN** a repository's HEAD is detached
- **THEN** its BRANCH shows `(detached <short sha>)`

### Requirement: Workspace summary
At the start of the dashboard the system SHALL print the lines `Workspace`, `Projects`, `Clean`, `Modified` and `Untracked`, with the colons aligned: the target directory and the number of repositories in each class. Every repository SHALL be counted in exactly one of Clean, Modified or Untracked, so those three counts add up to `Projects`.

#### Scenario: Counts add up
- **WHEN** there are 4 repositories: 2 clean, 1 with a modified tracked file and 1 with only an untracked file
- **THEN** the summary shows `Projects  : 4`, `Clean     : 2`, `Modified  : 1` and `Untracked : 1`

#### Scenario: Both modified and untracked files
- **WHEN** a repository has a modified tracked file and an untracked file
- **THEN** it is counted once, as Modified

### Requirement: Project status
The STATUS column SHALL show the first that applies: `Conflict` when a file is conflicted or a merge, rebase, cherry-pick or revert is in progress; `Modified` when a tracked file is changed, staged, added or deleted; `Untracked` when the only changes are untracked files; otherwise `Clean`. `Conflict` SHALL be counted as Modified in the summary.

#### Scenario: Only untracked files
- **WHEN** a repository has untracked files and no other change
- **THEN** its STATUS is `Untracked`

#### Scenario: Merge in progress
- **WHEN** a repository has a merge in progress
- **THEN** its STATUS is `Conflict` and it is counted as Modified

### Requirement: Sync column
The SYNC column SHALL compare the current branch with the local remote-tracking ref `origin/<branch>`, without contacting the network: `Up to date`, ahead by N, behind by M, both, `No upstream` when `origin/<branch>` does not exist, or `-` when HEAD is detached. The command SHALL NOT fetch.

#### Scenario: Ahead and behind
- **WHEN** a branch has 2 commits that `origin/<branch>` lacks and `origin/<branch>` has 3 that the branch lacks
- **THEN** its SYNC shows ahead 2 and behind 3

#### Scenario: Branch not on origin
- **WHEN** the current branch has no `origin/<branch>` ref
- **THEN** its SYNC is `No upstream`

#### Scenario: Detached HEAD
- **WHEN** a repository's HEAD is detached
- **THEN** its SYNC is `-`

### Requirement: Unicode and ASCII rendering
The system SHALL draw the dashboard with box-drawing borders and the symbols `✓` Clean, `!` Modified, `?` Untracked, `✗` Conflict, `↑` ahead and `↓` behind only when the terminal is detected as Unicode-capable. Otherwise it SHALL print the same content with `+`, `-` and `|` borders and the words `Ahead` and `Behind` in place of the arrows, and no other symbols.

#### Scenario: UTF-8 terminal
- **WHEN** `LANG=en_US.UTF-8` and `jef which --status` runs
- **THEN** the table uses `┌ ─ ┬ ┐ │` borders and rows such as `✓ Clean` and `↑ 2`

#### Scenario: No UTF-8 locale
- **WHEN** `LC_ALL=C` and `jef which --status` runs
- **THEN** the output contains only ASCII characters, the table uses `+ - |`, and SYNC reads `Ahead 2, Behind 3` instead of arrows

#### Scenario: Dumb terminal
- **WHEN** `TERM=dumb` and `jef which --status` runs
- **THEN** the output is the ASCII form

### Requirement: Unicode detection
On Unix-like systems the terminal SHALL count as Unicode-capable when the first non-empty of `LC_ALL`, `LC_CTYPE` and `LANG` names UTF-8 and `TERM` is neither `dumb` nor `linux`. On Windows it SHALL count as Unicode-capable only when `WT_SESSION` or `TERM_PROGRAM` is set. The decision does not depend on whether output is redirected.

#### Scenario: Locale precedence
- **WHEN** `LC_ALL=C` and `LANG=en_US.UTF-8`
- **THEN** the ASCII form is used

#### Scenario: Windows console without a modern terminal
- **WHEN** the system is Windows and neither `WT_SESSION` nor `TERM_PROGRAM` is set
- **THEN** the ASCII form is used

### Requirement: Legend
The last line SHALL be `Legend:` followed by each symbol and its meaning, separated by two spaces: `✓ Clean  ! Modified  ? Untracked  ✗ Conflict  ↑ Ahead  ↓ Behind`. In the ASCII form it SHALL list only the words: `Legend: Clean  Modified  Untracked  Conflict  Ahead  Behind`.

#### Scenario: Unicode legend
- **WHEN** the dashboard is printed in the Unicode form
- **THEN** the last line is `Legend: ✓ Clean  ! Modified  ? Untracked  ✗ Conflict  ↑ Ahead  ↓ Behind`

#### Scenario: ASCII legend
- **WHEN** the dashboard is printed in the ASCII form
- **THEN** the last line is `Legend: Clean  Modified  Untracked  Conflict  Ahead  Behind`
