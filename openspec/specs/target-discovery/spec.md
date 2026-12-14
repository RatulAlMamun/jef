# target-discovery Specification

## Purpose
Shared behaviour every jef command uses to decide which repositories to operate on: configuration loading, target directory resolution, child-directory iteration, directory skipping.

## Requirements

### Requirement: Target directory resolution
The system SHALL use the first of these as the target directory: the `-d`/`--directory` option, the `JEF_TARGET_DIR` environment variable, the `target_dir` configuration key. It SHALL exit with status 1 and a message when none is set or the path is not a directory. Paths containing spaces or other shell-special characters SHALL work.

#### Scenario: Flag overrides env
- **WHEN** `JEF_TARGET_DIR` and `target_dir` are set and the user passes `--directory /other`
- **THEN** `/other` is used as the target directory

#### Scenario: Env overrides config
- **WHEN** `JEF_TARGET_DIR=/env` and `target_dir = "/cfg"` are set and no flag is given
- **THEN** `/env` is used

#### Scenario: No target configured
- **WHEN** no option, environment variable or configuration value gives a target
- **THEN** the command prints that the target directory is not set, exits with status 1 and does not touch any repository

#### Scenario: Invalid target
- **WHEN** the resolved target path is not an existing directory
- **THEN** the command prints that it is not a valid directory and exits with status 1

#### Scenario: Target directory containing a space
- **WHEN** the target directory is `/home/me/my work` and contains repositories
- **THEN** every command operates on those repositories

### Requirement: First-level git repositories only
The system SHALL operate only on immediate child directories of the target directory that contain a `.git` entry (a directory, or a file as in linked worktrees and submodules), and SHALL silently ignore other children. Child directory names containing spaces SHALL be handled correctly.

#### Scenario: Non-repo child
- **WHEN** a child directory has no `.git` entry
- **THEN** it is skipped without output

#### Scenario: Nested repositories
- **WHEN** a git repository exists two or more levels below the target directory
- **THEN** it is not operated on

#### Scenario: Linked worktree or submodule
- **WHEN** a child directory's `.git` is a file (a linked worktree or a submodule checkout)
- **THEN** it is treated as a repository

#### Scenario: Repository name with a space
- **WHEN** a child repository is named `repo one`
- **THEN** commands operate on it and show its full name

### Requirement: Skipping directories
The system SHALL skip any child directory whose name exactly matches an entry of the `skip_dirs` array in the configuration, in every command. Entries are used as given: literal names, not globs, and a name containing spaces is an ordinary name. A `skip_dirs` value that is not an array of strings SHALL be a configuration error naming `skip_dirs` (exit 1).

#### Scenario: Comma separated list
- **WHEN** `skip_dirs = ["archived", "playground"]` and the target contains `archived`, `playground` and `api`
- **THEN** only `api` is considered

#### Scenario: Name with a space
- **WHEN** `skip_dirs = ["old work"]` and the target contains `old work`
- **THEN** `old work` is skipped

#### Scenario: Space separated list rejected
- **WHEN** `skip_dirs = "archived playground"` (a string instead of an array) and a command is run
- **THEN** the configuration error names `skip_dirs` and the exit status is 1

#### Scenario: Help with invalid value
- **WHEN** `skip_dirs = "a b"` and the user runs a command with `--help`
- **THEN** the usage is printed and the exit status is 0

#### Scenario: Empty SKIP_DIRS
- **WHEN** `skip_dirs = []` or `skip_dirs` is unset
- **THEN** no directory is skipped

### Requirement: Argument count validation
Commands that take positional arguments SHALL exit with status 2 when a required positional argument is missing, an extra argument is given, or an option is unknown. The error SHALL be clap's message, naming the missing arguments or the unexpected value, followed by the usage, on stderr.

#### Scenario: Missing branch argument
- **WHEN** the user runs `jef checkout` with no branch
- **THEN** clap reports that the required argument was not provided, nothing else runs and the exit status is 2

#### Scenario: Extra argument
- **WHEN** the user runs `jef which extra`
- **THEN** clap reports an unexpected argument and the exit status is 2

#### Scenario: Singular wording for push
- **WHEN** the user runs `jef push` with no branch
- **THEN** clap reports that the required argument was not provided and the exit status is 2

### Requirement: Branch names are treated as data
Commands that take branch names SHALL treat them as literal values: names are never word-split or glob-expanded, local-branch existence is checked against exactly `refs/heads/<name>`, and a name starting with `-` SHALL be rejected (exit status 2) so it is never interpreted as a git option.

#### Scenario: Local branch check is exact
- **WHEN** a repository has a branch `feature/x` and the user runs `jef checkout x`
- **THEN** that repository is not matched

#### Scenario: Branch name starting with a dash
- **WHEN** the user passes a branch name beginning with `-` (for example `jef checkout -- -x`)
- **THEN** the command prints that it is not a valid branch name, exits with status 2 and git is never invoked with the name

### Requirement: Command help and usage
Every jef command SHALL accept `-h`/`--help`, print its usage to stdout and exit 0 without touching any repository, whether or not a target directory is configured. The global options `-d`, `-m`, `-j` and `--no-color` SHALL be accepted before or after the subcommand, except for `jef exec` (see repo-exec). An unrecognised option SHALL print clap's error and usage to stderr and exit 2.

#### Scenario: Help requested
- **WHEN** the user runs `jef checkout --help` with no target directory configured
- **THEN** the usage is printed and the exit status is 0

#### Scenario: Global option after the command
- **WHEN** the user runs `jef pull main -m alpha`
- **THEN** only `alpha` is pulled

#### Scenario: Unknown option
- **WHEN** the user runs `jef which --bogus`
- **THEN** an "unexpected argument" error and the usage are printed to stderr and the exit status is 2

#### Scenario: Option not supported by the command
- **WHEN** the user runs `jef checkout -c`
- **THEN** it is treated as an unknown option with exit status 2

### Requirement: Colour output only on a terminal
The system SHALL emit colour only when standard output is a terminal, `NO_COLOR` is unset or empty and `--no-color` is not given; otherwise it SHALL print plain text. Progress lines SHALL be written to stderr only when stderr is a terminal. Output of `jef find` and `jef which` redirected to a file SHALL contain no escape sequences.

#### Scenario: Piped output is plain
- **WHEN** `jef which` or `jef find <branch>` output is piped to another program
- **THEN** it contains no escape characters

#### Scenario: NO_COLOR set
- **WHEN** `NO_COLOR` is set to a non-empty value
- **THEN** no colour codes are printed even on a terminal

#### Scenario: Colour tool unavailable
- **WHEN** `TERM=dumb` is set, or standard output is not a terminal, and the command is run on a terminal
- **THEN** plain text is printed and the command runs normally

#### Scenario: --no-color on a terminal
- **WHEN** the user runs `jef status --no-color` on a terminal
- **THEN** no colour codes are printed

### Requirement: End-of-run summary
The checkout, delete, fetch, merge, pull and push commands SHALL print one line "Summary: X done, Y failed, Z skipped" after visiting all repositories; `find` and `which` SHALL NOT. Colour SHALL come only from the standard colour variables, so the line is plain when output is not a terminal.

#### Scenario: Outcome meanings
- **WHEN** a repository's git operation succeeds (or, with `--dry-run`, would be performed)
- **THEN** it counts as done; a failed git command or failed checkout counts as failed; a repository where the operation does not apply (for example the branch is absent) counts as skipped

#### Scenario: Mixed outcome
- **WHEN** `jef push feat` runs over three repositories and only one has `feat`
- **THEN** the last line is "Summary: 1 done, 0 failed, 2 skipped"

### Requirement: Failure exit status
The commands that print a summary SHALL exit with status 3 when at least one repository failed, and with status 0 otherwise. Statuses 1 (target directory problem), 2 (usage error) and 127 (unknown command) are unchanged.

#### Scenario: Repository failure
- **WHEN** a merge conflicts in one repository
- **THEN** the summary reports 1 failed and the exit status is 3

#### Scenario: Nothing failed
- **WHEN** every visited repository is done or skipped
- **THEN** the exit status is 0

### Requirement: Repository filter
Every command that operates on repositories (checkout, delete, exec, fetch, find, merge, merged, migrate, pull, push, rebase, stash, status, sync, which) SHALL accept `-m`/`--repo REPOS`: directory names separated by commas or whitespace, repeatable (values accumulate). When given, the command SHALL operate only on the named repositories, in the usual order, as if the others did not exist: they are not visited, printed, counted, or considered by checks such as "does not exist in any repository".

#### Scenario: Filtered run
- **WHEN** `jef fetch -m alpha,gamma` is run in a target with `alpha`, `beta` and `gamma`
- **THEN** only `alpha` and `gamma` are fetched and printed, and the summary counts only them

#### Scenario: Repeated flag
- **WHEN** `jef pull -m alpha --repo beta main` is run
- **THEN** `alpha` and `beta` are pulled and `gamma` is not touched

#### Scenario: Branch checks see only the named repositories
- **WHEN** `jef merge -m alpha feat main` is run and only `beta` has `feat`
- **THEN** "Branch 'feat' does not exist in any repository" is printed and the command exits 2

### Requirement: Repository filter in banner and help
Commands that print a banner SHALL show "Repositories: all" without `-m` and the names as given with it. Each command's `--help` SHALL list `-m, --repo REPOS`.

#### Scenario: Banner
- **WHEN** `jef pull -m alpha,beta main` is run
- **THEN** the banner shows "Repositories: alpha,beta"

### Requirement: Unknown repository names
A name given to `-m` that is not a repository the command would visit SHALL print "unknown repository '<name>' (not a git repository in the target directory, or listed in skip_dirs)" to stderr and exit 2 before any repository is touched, question asked or plan printed.

#### Scenario: Unknown name
- **WHEN** `jef push -m alpha,nosuch feat` is run
- **THEN** the unknown-repository error is printed, nothing is pushed and the command exits 2

#### Scenario: Skipped directory named
- **WHEN** `skipme` is in `skip_dirs` and `jef which -m skipme` is run
- **THEN** the unknown-repository error names the directory and the command exits 2

### Requirement: Migrate entries outside the filter
`jef migrate -m REPOS` SHALL NOT warn about `[migrate]` entries for repositories that exist but were not named with `-m`; it still warns about entries naming no repository of the target directory.

#### Scenario: Entry for a repository left out
- **WHEN** the `[migrate]` table has entries for `alpha` and `beta` and `jef migrate -m alpha` is run
- **THEN** only `alpha`'s command runs and no warning mentions `beta`

### Requirement: Proxy environment left as is
No jef command SHALL change the proxy variables (`HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY`, upper and lower case) or offer an option to; git runs with the environment it was started with. `-c` and `--clear-proxy` are not options of any command and SHALL be unknown options (exit 2).

#### Scenario: Proxy kept
- **WHEN** `HTTPS_PROXY` is set and `jef fetch` is run
- **THEN** git runs with `HTTPS_PROXY` unchanged

#### Scenario: Removed flag
- **WHEN** `jef fetch -c` or `jef fetch --clear-proxy` is run
- **THEN** an unexpected-argument error is printed and the command exits 2

### Requirement: Configuration file location
jef SHALL read its configuration from the first of: the path in `JEF_CONFIG` when set; `$XDG_CONFIG_HOME/jef/config.toml` when `XDG_CONFIG_HOME` is set and non-empty; `%APPDATA%\jef\config.toml` on Windows; `~/.config/jef/config.toml` on macOS and Linux. A missing file SHALL be treated as an empty configuration and SHALL NOT be an error.

#### Scenario: Default location on Linux
- **WHEN** neither `JEF_CONFIG` nor `XDG_CONFIG_HOME` is set on Linux
- **THEN** the configuration is read from `~/.config/jef/config.toml`

#### Scenario: XDG location
- **WHEN** `XDG_CONFIG_HOME=/x` is set and `JEF_CONFIG` is not
- **THEN** the configuration is read from `/x/jef/config.toml`

#### Scenario: Missing file
- **WHEN** the configuration file does not exist
- **THEN** the command runs with no configured values and no error is printed

### Requirement: Configuration keys
The configuration file SHALL accept the keys `target_dir` (string; a leading `~` is expanded), `default_branch` (string), `protected_branches` and `skip_dirs` (arrays of strings), the `[migrate]` table mapping repository directory names to shell commands, and the `[forges]` table mapping git host names to `github`, `gitlab` or `bitbucket`. Any other key, at top level or inside a table, SHALL be an error that names the key and exits 1.

#### Scenario: Unknown key
- **WHEN** the file contains `targetdir = "x"`
- **THEN** the error names `targetdir` and the exit status is 1

#### Scenario: Values used
- **WHEN** the file sets `default_branch = "trunk"`
- **THEN** commands that need the default branch use `trunk`

#### Scenario: Forges table
- **WHEN** the file sets `forges = { "git.example.com" = "gitlab" }`
- **THEN** `jef compare` builds GitLab compare URLs for repositories on `git.example.com`

### Requirement: Config subcommands
`jef config path` SHALL print the configuration file path. `jef config show` SHALL print the effective configuration as TOML. `jef config edit` SHALL open the file in `$VISUAL`, else `$EDITOR`, else `vi` (`notepad` on Windows), first creating it from the commented template when it is missing. No config subcommand SHALL need a target directory.

#### Scenario: Path
- **WHEN** the user runs `jef config path` with `JEF_CONFIG=/tmp/j.toml`
- **THEN** the output is `/tmp/j.toml` and the exit status is 0

#### Scenario: XDG path
- **WHEN** the user runs `jef config path` with `XDG_CONFIG_HOME=/x` set and `JEF_CONFIG` not set
- **THEN** the output is `/x/jef/config.toml` and the exit status is 0

#### Scenario: Show
- **WHEN** the user runs `jef config show` with no file
- **THEN** the effective configuration is printed as TOML (an empty document) and the exit status is 0

### Requirement: Config init and .env import
`jef config init` SHALL write the commented template to the configuration path and SHALL refuse to overwrite an existing file unless `--force` is given (exit 1). If `~/.jef/.env` exists, init SHALL import it instead of writing the template: its `KEY=VALUE` lines are read as data and never executed, `TARGET_DIR`, `DEFAULT_BRANCH`, `SKIP_DIRS` and `PROTECTED_BRANCHES` map to their TOML keys (comma lists become arrays), and `MIGRATE_CMDS` becomes the `[migrate]` table.

#### Scenario: Template
- **WHEN** no configuration file exists and the user runs `jef config init`
- **THEN** the template is written to the configuration path and the exit status is 0

#### Scenario: Refuse to overwrite
- **WHEN** the configuration file exists and the user runs `jef config init` without `--force`
- **THEN** the file is unchanged and the exit status is 1

#### Scenario: Import
- **WHEN** `~/.jef/.env` contains `SKIP_DIRS=archived, playground` and `MIGRATE_CMDS=alpha:make migrate`
- **THEN** the written file has `skip_dirs = ["archived", "playground"]` and an `[migrate]` entry `alpha = "make migrate"`

### Requirement: Parallel jobs option
The global `-j`/`--jobs N` option SHALL accept a positive integer, before or after the subcommand; any other value, or a missing value, SHALL be a usage error (exit 2). Commands that run per repository SHALL use up to N repositories at once and print their output in repository order. The default SHALL be the number of CPUs for `fetch`, `find`, `compare`, `status`, `merged` and `sync`, and 1 for every other command.

#### Scenario: Option after the subcommand
- **WHEN** `jef pull main -j 2` is run
- **THEN** its output is the same as that of `jef pull main -j 1`

#### Scenario: Default job count
- **WHEN** `jef status` is run without `-j`
- **THEN** up to as many repositories as there are CPUs are processed at once

#### Scenario: Invalid job count
- **WHEN** `jef status -j 0` is run
- **THEN** a usage error is printed and the exit status is 2

### Requirement: Collected output keeps its order
When a repository's output is collected to be printed later (more than one job), the system SHALL capture each command's stdout and stderr together, so the printed text keeps the order the command wrote it in. With one job, output SHALL stream straight to the terminal as before.

#### Scenario: Errors stay where they happened
- **WHEN** `jef exec -j 2 'echo one; echo two >&2; echo three'` is run
- **THEN** each repository's header is followed by `one`, `two` and `three` in that order

### Requirement: Progress line
While a command works through the repositories, the system SHALL show one progress line on stderr: a spinner, a 20-cell bar, "N/M" (repositories finished and in this run) and the names of the repositories being worked on, cut to the terminal width so it never wraps. It SHALL be shown with one job as well as with several, and only when stderr is a terminal, `TERM` is not `dumb` and the global option `--no-progress` is not given.

#### Scenario: Progress on a terminal
- **WHEN** `jef status` runs on a terminal with 10 repositories, 3 finished and `api` and `web` in progress
- **THEN** stderr shows a line like `⠹ [██████░░░░░░░░░░░░░░] 3/10 api, web` that is gone when the table is printed

#### Scenario: Not a terminal
- **WHEN** stderr is redirected to a file or a pipe
- **THEN** no progress text is written

#### Scenario: Turned off
- **WHEN** the user runs `jef status --no-progress` on a terminal
- **THEN** no progress line is shown

### Requirement: Progress line stays out of the output
The progress line SHALL never be mixed into the output. It SHALL be cleared before jef writes to stdout and drawn again only after a complete line; hidden while a child process writes to the terminal itself (streamed git output, `jef exec`, `jef migrate`) and while a question or the repository picker is shown; and removed when the run ends.

#### Scenario: Streamed output
- **WHEN** `jef exec -j 1 'git fetch'` runs on a terminal
- **THEN** the progress line is hidden while git writes and each repository's header and output appear unbroken

#### Scenario: Question
- **WHEN** `jef delete feature-x` asks for confirmation on a terminal
- **THEN** the question is shown without a progress line on it
