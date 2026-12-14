## MODIFIED Requirements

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
