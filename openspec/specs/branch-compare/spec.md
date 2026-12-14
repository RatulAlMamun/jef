# branch-compare Specification

## Purpose
Opening the git host's compare page for a branch against a base branch in every repository (`jef compare <branch> [base]`).

## Requirements

### Requirement: Compare pages in the browser
`jef compare <branch> [base]` SHALL, for every repository whose `origin` has both `<branch>` and the base branch, open the git host's compare page showing the changes in `<branch>` compared against the base, and print `Opened <url>` under that repository's `Working directory <name>` header. Repositories where `origin` lacks either branch, or where both names are the same, SHALL be skipped with the reason. Both names SHALL be validated as branch names (exit 2 when invalid).

#### Scenario: Two repositories with the branch
- **WHEN** origin has `feature` and `main` in `api` and `web` but not `feature` in `billing`, and the user runs `jef compare feature main`
- **THEN** a compare page opens for `api` and for `web`, `billing` is reported as skipped because `feature` is not on origin, and the summary counts 2 done and 1 skipped

### Requirement: Default base branch
When `base` is not given, the base SHALL be `default_branch` from the configuration when it is set; otherwise, per repository, origin's HEAD branch (the local `refs/remotes/origin/HEAD`, else asked from origin), else `main` when origin has it, else `master`.

#### Scenario: Configured default branch
- **WHEN** `default_branch = "develop"` is set and the user runs `jef compare feature`
- **THEN** every compare page compares `feature` against `develop`

#### Scenario: No configured default branch
- **WHEN** `default_branch` is not set, a repository's origin HEAD is unknown and origin has `master` but not `main`
- **THEN** that repository's compare page compares against `master`

### Requirement: Web address from origin
The web address SHALL be derived from the raw `remote.origin.url` (scp-style `git@host:path`, `ssh://`, `https://` or `http://`), removing credentials, the ssh port and a trailing `.git`; `http` is kept and everything else becomes `https`. A repository whose origin is not a web address, such as a local path, SHALL be skipped with the reason.

#### Scenario: SSH remote
- **WHEN** origin is `ssh://git@github.com:22/acme/api.git`
- **THEN** the web address is `https://github.com/acme/api`

### Requirement: Compare URL per host kind
The host kind SHALL come from the `[forges]` configuration table when it names the host, else from the host name: `github.com` is GitHub, a name containing `gitlab` is GitLab, `bitbucket.org` is Bitbucket. The compare URL SHALL follow that kind's format (GitHub `<web>/compare/<base>...<branch>`, GitLab `<web>/-/compare/<base>...<branch>`, Bitbucket `<web>/branches/compare/<branch>%0D<base>`). An unknown kind SHALL skip the repository with a message naming the host and `[forges]`.

#### Scenario: Self-hosted GitLab
- **WHEN** origin is `git@git.example.com:team/api.git` and the configuration has `forges = { "git.example.com" = "gitlab" }`
- **THEN** the URL is `https://git.example.com/team/api/-/compare/main...feature`

#### Scenario: Branch name with special characters
- **WHEN** the branch is `fix#1` on GitHub
- **THEN** the URL ends in `...fix%231`, while `/` in branch names is kept as is

#### Scenario: Unknown host
- **WHEN** origin is on `git.example.com` and `[forges]` does not name it
- **THEN** the repository is skipped with a message naming `git.example.com` and `[forges]`

### Requirement: Dry run and browser choice
With `-n`/`--dry-run`, `jef compare` SHALL print `Would open <url>` for each repository and open nothing. Otherwise each URL SHALL be opened with the program named by `JEF_BROWSER` when it is set (the URL as its only argument), else with the system default (`open` on macOS, `rundll32 url.dll,FileProtocolHandler` on Windows, `xdg-open` elsewhere), never through a shell. A launcher that cannot be started or exits with an error SHALL count that repository as failed (exit 3).

#### Scenario: Dry run
- **WHEN** the user runs `jef compare feature main -n`
- **THEN** the URLs are printed with `Would open` and no browser is started
