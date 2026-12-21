<div align="center">

# jef

**One command, every repository.**<br>
<sub>Because `cd ../next-service && git checkout feature` gets old by the third repository.</sub>

Find, check out, pull, push, merge, rebase, sync and clean up branches across all the git repositories of a project at once.

[![CI](https://github.com/shateelahmed/jef/actions/workflows/ci.yml/badge.svg)](https://github.com/shateelahmed/jef/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/shateelahmed/jef?sort=semver)](https://github.com/shateelahmed/jef/releases/latest)
[![License: MIT](https://img.shields.io/github/license/shateelahmed/jef)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![Written in Rust](https://img.shields.io/badge/written%20in-Rust-orange?logo=rust)

[Install](#installation) · [Quick start](#quick-start) · [Commands](#commands) · [Configuration](#configuration) · [Changelog](CHANGELOG.md)

<br>

![jef status, find, checkout and merged across four repositories](docs/demo/demo.gif)

</div>

---

jef is a multi-repo git CLI: it runs git commands across every first-level git repository in a directory. It is made for projects split into many microservices, each in its own repository, and for the people who have to keep all of them on the same branch.

## Why jef?

Say your project `amazing` has 10 microservices and you are working on two features, `awesome` and `cool`. `awesome` lives in 3 of the repositories and `cool` in 5, with 2 in common. You switch between them all day, and at some point you push half a feature from the wrong branch. Everyone has been there.

jef finds, checks out, pulls, pushes, merges, rebases or deletes a branch in every repository that has it, with one command. You keep thinking about the feature; jef keeps track of the ten folders.

- ⚡ **Fast:** commands that only read or fetch run across repositories in parallel, and output is still printed in repository order. Speed without the scramble.
- 🛡️ **Safe:** `--dry-run` shows what would happen, commands that delete or rewrite branches ask first, and `jef merged` never deletes protected branches. It is enthusiastic, not reckless.
- 🎯 **Focused:** `-m api,web` limits any command to the repositories you name. The other eight can sit this one out.
- 📦 **Simple:** a single binary for macOS, Linux and Windows. It needs nothing but git, which you already have, because you have ten repositories.

## How jef compares

There are good tools in this space, and the right one depends on how you work. A short, honest guide:

| | jef | [gita](https://github.com/nosarthur/gita) | [mani](https://github.com/alajmo/mani) | [myrepos](https://myrepos.branchable.com/) (`mr`) | [repo](https://gerrit.googlesource.com/git-repo) |
|---|---|---|---|---|---|
| Finds repositories | every git repository in one folder, nothing to register | repositories you add (`gita add`) | projects listed in `mani.yaml` | repositories listed in `.mrconfig` | a manifest file |
| Built around | branches across repositories | an overview of many repositories | tasks you define | running commands in many repositories | checking out and syncing a manifest |
| Version control systems | git | git | anything with a shell | git, Mercurial, Subversion and more | git |
| Install | one binary | Python (pip) | one binary | Perl script | Python script |

**Pick jef** when your repositories already sit side by side in one folder and your day is about branches: finding a feature branch, switching every repository to it, keeping it up to date and cleaning up afterwards. Those are built-in commands, not tasks you write, and the ones that change something show a plan with `--dry-run` and ask before deleting or rewriting branches.

**Pick something else** when your repositories live all over the disk or need cloning from a list (mani, repo), when you want your own named tasks (mani), or when you use version control systems other than git (myrepos).

## Quick start

```sh
jef config init                 # create ~/.config/jef/config.toml
jef config edit                 # set target_dir to your project folder, e.g. ~/work/amazing
```

See every repository at a glance, before the stand-up asks:

```console
$ jef status
Target directory: ~/work/amazing
Repositories: all
Fetch: false

Repository  Branch   Origin         Changes    Stashes  State
api         awesome  up to date     clean      -
billing     main     up to date     clean      -
web         awesome  up to date     1 changed  -
worker      cool     not on origin  clean      1

Total: 4 repositories, 1 with changes, 1 not up to date, 0 in progress
```

Find out where a branch lives, then switch to it everywhere it exists (and nowhere it does not):

```console
$ jef find awesome
Target directory: ~/work/amazing
Repositories: all
Branch to find: awesome

+-----------+-------+--------+
| Directory | Local | Remote |
+-----------+-------+--------+
| api       |   ✔   |   ✔    |
| billing   |   ✘   |   ✘    |
| web       |   ✔   |   ✔    |
| worker    |   ✘   |   ✘    |
+-----------+-------+--------+

$ jef checkout awesome
Working directory api
Checked out

Working directory web
Checked out

Summary: 2 done, 0 failed, 2 skipped
```

Clean up the branches that were merged months ago and are still hanging around:

```console
$ jef merged
billing (2)
  local (1)
    - fix-login
  remote (1)
    - origin/fix-login

worker (1)
  local (1)
    - cool (checked out, kept)

Summary: 2 done, 0 failed, 2 skipped
```

Add `-D` to delete them, or `-D -n` to see what would be deleted first. jef asks before deleting anything, and keeps the branch you are standing on.

## Installation

jef is a single binary with no runtime dependencies besides git. Releases are built for:

- macOS: Apple silicon (aarch64) and Intel (x86_64)
- Linux: x86_64 and aarch64 (glibc)
- Windows: x86_64

Pick whichever your machine already speaks. Package managers also keep jef up to date.

### Homebrew (macOS and Linux)
```sh
brew install shateelahmed/tap/jef
```

### apt (Debian, Ubuntu and friends)
```sh
curl -fsSL https://shateelahmed.github.io/jef/apt/jef.gpg | sudo tee /usr/share/keyrings/jef.gpg > /dev/null
echo "deb [signed-by=/usr/share/keyrings/jef.gpg] https://shateelahmed.github.io/jef/apt stable main" | sudo tee /etc/apt/sources.list.d/jef.list
sudo apt update && sudo apt install jef
```
The package installs shell completions for bash, zsh and fish too. Release candidates are in the `unstable` suite, for the brave.

### winget (Windows)
```powershell
winget install ShateelAhmed.jef
```
New versions reach winget after Microsoft reviews them, usually within a few days of a release. Until then, use the install script below.

### Scoop (Windows)
```powershell
scoop bucket add shateelahmed https://github.com/shateelahmed/scoop-bucket
scoop install jef
```

### AUR (Arch Linux): coming soon
The `jef-bin` package is ready and will be published to the AUR soon. Until then, use the install script below or `cargo install jef --locked`.

### Install script (macOS and Linux)
```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/shateelahmed/jef/releases/latest/download/jef-installer.sh | sh
```

### Install script (Windows PowerShell)
```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/shateelahmed/jef/releases/latest/download/jef-installer.ps1 | iex"
```

The install scripts put `jef` in `~/.cargo/bin` (or `%USERPROFILE%\.cargo\bin`) and add that directory to your PATH. Open a new shell afterwards and check with `jef --version`.

### Archives
Each release on the [releases page](https://github.com/shateelahmed/jef/releases) also has one archive per platform, with a `.sha256` checksum. Unpack it and put `jef` on your PATH.

### With cargo
```sh
cargo install jef --locked
```

### Building from source
Needs a current stable Rust toolchain (see [rustup](https://rustup.rs)).
```sh
git clone https://github.com/shateelahmed/jef
cd jef
cargo build --release
./target/release/jef --version
```

## Upgrading from the bash version
The bash version kept its settings in `~/.jef/.env` and was installed into `~/.jef`. To move over:

1. Install the new version (above).
2. Run `jef config init`. It imports `~/.jef/.env` into the new config file (see [Configuration](#configuration)) and refuses to overwrite an existing config file unless you pass `--force`.
3. Check the result with `jef config show`.
4. Remove the old install by hand: delete `~/.jef` and the line that added it to your PATH in your shell rc file (for example `~/.zshrc` or `~/.bashrc`).

## Configuration

The config file is TOML. Every key is optional. An unknown key is an error that names the key.

Location:
- `$XDG_CONFIG_HOME/jef/config.toml` if `XDG_CONFIG_HOME` is set
- otherwise `~/.config/jef/config.toml` on macOS and Linux
- `%APPDATA%\jef\config.toml` on Windows
- `JEF_CONFIG` overrides the path

Keys:
- `target_dir`: the directory whose repositories jef works on. `~` is expanded.
- `default_branch`: used by `sync`, `merged` and `delete`. Without it those commands exit with an error. `compare` uses it as the default base when set.
- `protected_branches`: branch names or glob patterns that `merged` never lists or deletes. The default branch and origin's HEAD branch are always protected.
- `skip_dirs`: directory names every command skips (exact names).
- `[migrate]`: one command per repository directory name, used by `migrate`.
- `[forges]`: the kind of git host (`github`, `gitlab` or `bitbucket`) by host name, used by `compare`. Only needed for hosts whose name doesn't say it: `github.com`, `bitbucket.org` and hosts with `gitlab` in their name are recognised.

Example (see also [config.example.toml](config.example.toml)):

```toml
target_dir = "~/code"
default_branch = "main"
protected_branches = ["dev", "qa", "release/*"]
skip_dirs = ["archived"]

[migrate]
order-service = "docker exec order-app php artisan migrate --force"

[forges]
"git.example.com" = "gitlab"
```

Environment variables:
- `JEF_TARGET_DIR`: the target directory, overriding `target_dir`. `-d` overrides both.
- `JEF_CONFIG`: the config file to use instead of the default location.
- `NO_COLOR`: any non-empty value turns colour off.
- `JEF_BROWSER`: the program `compare` opens URLs with, instead of the system default.

Config commands:
- `jef config path`: print the config file path.
- `jef config show`: print the effective configuration as TOML.
- `jef config edit`: open the file in `$VISUAL` or `$EDITOR` (`vi`, or `notepad` on Windows). A missing file is created from a commented template first.
- `jef config init [--force]`: write the file. It imports `~/.jef/.env` when that exists, otherwise writes the template. It never overwrites an existing file without `--force`.

## Global options

These work before or after the command, for every command:

- `-d, --directory DIR`: the target directory (overrides the config file and `JEF_TARGET_DIR`).
- `-m, --repo REPOS`: only these repositories. Names are directory names. Separate them with commas or spaces, or repeat the option. All of these are the same:
  ```sh
  jef -m api,web status
  jef -m "api web" status
  jef -m api -m web status
  jef status -mapi -mweb
  jef status --repo=api --repo=web
  ```
  An unknown name is a usage error (exit 2) that is reported before anything runs.
- `-j, --jobs N`: process up to N repositories at once. The default is the number of CPUs for `fetch`, `find`, `compare`, `status`, `merged` and `sync`, and 1 for every other command. Output is always printed in repository order.
- `--no-color`: never colour the output.
- `--no-progress`: never show the progress line. On a terminal, jef shows a spinner, a bar and the repositories being worked on (`⠹ [██████░░░░░░░░░░░░░░] 3/10 api, web`) on stderr while it works, and clears it before printing anything. It is never shown when stderr is not a terminal.
- `-h, --help` and `-V, --version`.

Repositories are the first-level directories of the target directory that contain a `.git` entry, sorted by name, minus `skip_dirs`.

## Commands

Commands that change something accept `-n, --dry-run` to show what would happen, and the ones that ask for confirmation accept `-y, --yes` to skip the question. Without a terminal, a command that needs an answer stops with exit 2 unless `--yes` is given.

Most commands print a banner, a `Working directory <name>` header per repository, and a summary line such as `Summary: 1 done, 0 failed, 2 skipped`.

| Command | What it does |
|---|---|
| [`checkout`](#checkout) | Check out a branch in every repository that has it, or create one with `-b` |
| [`compare`](#compare) | Open the git host's compare page for a branch in every repository |
| [`delete`](#delete) | Delete a branch locally, and on origin with `-r` |
| [`exec`](#exec) | Run any command in every repository |
| [`fetch`](#fetch) | Fetch and prune every repository |
| [`find`](#find) | Show where a branch exists, locally and on origin |
| [`merge`](#merge) | Merge one branch into another, or `--abort` a merge |
| [`merged`](#merged) | List, and optionally delete, branches already merged into the default branch |
| [`migrate`](#migrate) | Run each repository's own command, such as a database migration |
| [`pull`](#pull) | Pull a branch wherever origin has it |
| [`push`](#push) | Push a branch wherever it exists locally |
| [`rebase`](#rebase) | Rebase one branch onto another, optionally force-pushing it |
| [`stash`](#stash) | Stash, pop, clear or list stashes |
| [`status`](#status) | Branch, origin position, changes, stashes and operation in progress, as one table |
| [`sync`](#sync) | Bring every local branch up to date with the default branch |
| [`which`](#which) | Show the branch each repository has checked out; `-s` shows a status dashboard |

### checkout
```sh
jef checkout <branch>
jef checkout -b <new_branch> <base>
```
Checks out `<branch>` in every repository that has it. With `-b`, creates `<new_branch>` from `<base>` in each repository and checks it out. Without `-m`, a picker opens so you can choose the repositories; it needs a terminal.

### compare
```sh
jef compare <branch> [base] [-n]
```
Opens a browser tab with the git host's compare page, showing the changes in `<branch>` against `[base]`, for every repository whose origin has both branches. Without `[base]`, it uses `default_branch` from the config, else each repository's origin HEAD branch, else `main`, else `master`. `-n` prints the URLs instead of opening them. GitHub, GitLab and Bitbucket are supported; name a self-hosted server in `[forges]` when its host name doesn't say which it is.
```sh
jef compare feature/login -n
```
```text
Working directory api
Would open https://github.com/acme/api/compare/main...feature/login

Working directory billing
Skipped: feature/login is not on origin

Summary: 1 done, 0 failed, 1 skipped
```

### delete
```sh
jef delete <branch> [-r] [-n] [-y]
```
Deletes the local `<branch>` in every repository that has it. `-r, --remote` also deletes it on origin (`--delete-remote-branch` is an alias). Refuses the default branch. Asks first unless `-y`.

### exec
```sh
jef exec [-n] [-b BRANCH] <command>...
```
Runs a command inside every repository. One argument runs through the shell (`sh -c` on macOS and Linux, `cmd /C` on Windows). Several arguments run as given, without a shell. Everything from the first word that is not an option is the command. `-b, --branch BRANCH` limits it to repositories with that branch checked out. The environment variable `JEF_REPO` holds the repository's directory name.
```sh
jef exec -n git log -1 --oneline
```
```text
Target directory: /Users/me/code
Repositories: all
Command: git log -1 --oneline
Branch filter: any
Jobs: 1
Dry run: true

Working directory api
Would run: git log -1 --oneline
...
```

### fetch
```sh
jef fetch
```
Runs `git fetch --all --prune` in every repository.

### find
```sh
jef find <branch>
```
Shows whether `<branch>` exists locally and on the remote in each repository.
```text
+-----------+-------+--------+
| Directory | Local | Remote |
+-----------+-------+--------+
| api       |   ✔   |   ✔    |
| billing   |   ✘   |   ✘    |
| web       |   ✔   |   ✘    |
+-----------+-------+--------+
```

### merge
```sh
jef merge <source> <target> [-n]
jef merge --abort [-n]
```
Merges `<source>` into `<target>` in every repository that has both. Repositories without one of them are skipped. `--abort` aborts the merge in progress in every repository that has one.

### merged
```sh
jef merged [-l] [-r] [-D] [-n] [-y] [--include-empty]
```
Lists branches already merged into `default_branch`. By default it looks at local and remote (origin) branches; `-l` and `-r` narrow it to one. `-D, --delete` deletes them after confirmation (with `-n` it only shows them, with `-y` it does not ask). `--include-empty` also deletes branches that have no commits of their own. Protected branches are never listed. Needs `default_branch`.
```text
Branches: local
Repositories: all
Delete: false
Dry run: false
Protected: dev
Total: 1 branch in 1 repository

web (1)
  local (1)
    - feature/login (checked out, kept)

Summary: 1 done, 0 failed, 2 skipped
```

### migrate
```sh
jef migrate [-n] [-b BRANCH]
```
Runs the command from the `[migrate]` table for each repository. Repositories without an entry are skipped. `-b, --branch BRANCH` only runs where that branch is checked out. Needs a `[migrate]` table.
```text
Target directory: /Users/me/code
Repositories: all
Branch filter: any
Jobs: 1
Dry run: true

Working directory api
Would run: echo migrating

Summary: 1 done, 0 failed, 2 skipped
```

### pull
```sh
jef pull <branch>
```
Fetches and pulls `<branch>` in every repository whose remote has it.

### push
```sh
jef push <branch> [-n]
```
Pushes `<branch>` to origin in every repository that has it locally. Repositories with nothing to push (for example, behind origin) are skipped.
```text
Working directory api
Nothing to push

Working directory web
Would push feature/login to origin

Summary: 1 done, 0 failed, 2 skipped
```

### rebase
```sh
jef rebase <branch> <onto> [-p] [-n] [-y]
```
Rebases `<branch>` onto `<onto>` in every repository that has both, after confirmation. If a rebase fails, it is aborted and that repository is left unchanged. `-p, --push` force-pushes the rebased branch with `--force-with-lease`.

### stash
```sh
jef stash [push] [-u] [-n]     # stash local changes (default action)
jef stash pop [-n]             # pop the latest stash
jef stash clear [-n] [-y]      # clear all stashes (asks first)
jef stash list                 # list stashes, changes nothing
```
`-u, --include-untracked` also stashes untracked files. Options of `push` go after the action: `jef stash -u pop` is a usage error, so write `jef stash pop` and `jef stash push -u`.

### status
```sh
jef status [-f]
```
Shows each repository's branch, origin position, local changes, stashes and any merge, rebase or cherry-pick in progress. Makes no network calls unless `-f, --fetch` is given, which runs `git fetch --prune origin` first.
```text
Repository  Branch         Origin         Changes    Stashes  State
api         main           up to date     clean      -
billing     main           up to date     1 changed  -
web         feature/login  not on origin  clean      -

Total: 3 repositories, 1 with changes, 1 not up to date, 0 in progress
```

### sync
```sh
jef sync [-r] [-n] [-y]
```
Pulls `default_branch` and brings it into every other local branch, then pushes each branch that is on origin. It merges by default; `-r, --rebase` rebases the branches onto the default branch and force-pushes them with `--force-with-lease`. Asks first unless `-y`. Needs `default_branch`.
```text
Default branch: main
Mode: merge
Repositories: all
Dry run: true

Would sync these branches (merge main into each, then push where on origin):
  Total: 2 branches in 2 repositories

  api (1)
    - feature/login

  billing
    no other branches

  web (1)
    - feature/login

Summary: 3 done, 0 failed, 0 skipped
```

### which
```sh
jef which
jef which -s    # or --status
```
Shows the branch checked out in each repository. With `-s` it shows a dashboard instead: how many repositories are clean, modified or untracked, and each one's branch, status and position against origin. (`jef status` is the detailed table with stashes and operations; `jef which -s` is the summary.)
```text
Repository  Branch
api         main
billing     main
web         feature/login
```

`jef which -s`:
```text
Workspace : ~/work/amazing
Projects  : 3
Clean     : 2
Modified  : 1
Untracked : 0

┌─────────┬───────────────┬────────────┬────────────┐
│ PROJECT │ BRANCH        │ STATUS     │ SYNC       │
├─────────┼───────────────┼────────────┼────────────┤
│ api     │ main          │ ✓ Clean    │ Up to date │
│ billing │ main          │ ✓ Clean    │ Up to date │
│ web     │ feature/login │ ! Modified │ ↑ 2        │
└─────────┴───────────────┴────────────┴────────────┘

Legend: ✓ Clean  ! Modified  ? Untracked  ✗ Conflict  ↑ Ahead  ↓ Behind
```

Every repository is counted once, in the first class that applies: `Conflict` (a conflicted file, or a merge, rebase, cherry-pick or revert in progress, counted as Modified in the summary), `Modified` (changed tracked files, even with untracked ones), `Untracked` (only untracked files), else `Clean`. SYNC compares the branch with `origin/<branch>` as last fetched (`No upstream` when origin does not have it, `-` on a detached HEAD). `which` never contacts the network, with or without `-s`; run `jef fetch` or `jef status -f` first for a fresh view.

The dashboard's borders and symbols are Unicode only when the terminal can show them: a UTF-8 locale on Linux and macOS (`LC_ALL`, `LC_CTYPE` or `LANG`) with `TERM` not `dumb` or `linux`, or Windows Terminal or a `TERM_PROGRAM` terminal on Windows. Otherwise the same dashboard is printed in plain ASCII, with `+ - |` borders and words instead of symbols (`Ahead 2, Behind 3` for `↑ 2 ↓ 3`).

## Exit codes
- `0`: success.
- `1`: a target directory or configuration problem, a missing required setting (`default_branch`, the `[migrate]` table), or a declined prompt.
- `2`: usage error: a bad option or value, an unknown `-m` name, an invalid branch name, a prompt with no terminal and no `--yes`.
- `3`: at least one repository failed. The summary says which.

## Shell completions
```sh
jef completions zsh > ~/.zfunc/_jef       # add ~/.zfunc to fpath before compinit
jef completions bash > ~/.local/share/bash-completion/completions/jef
jef completions fish > ~/.config/fish/completions/jef.fish
```
Also supported: `powershell` and `elvish`.

## Using jef with AI agents

The repository ships an [Agent Skill](https://agentskills.io) in [`skills/jef/SKILL.md`](skills/jef/SKILL.md). It teaches a coding agent the commands, the exit codes, and to look before it touches anything: read-only commands first, `--dry-run` before changes, and `--yes` only after you approve the plan. Any agent that supports Agent Skills can use it, for example Claude Code, OpenAI Codex, Gemini CLI, GitHub Copilot and Cursor.

Install it with the [skills](https://github.com/vercel-labs/skills) CLI:
```sh
npx skills add shateelahmed/jef
```
Or copy the `skills/jef` folder into your agent's skills folder, for example `~/.claude/skills/` for Claude Code.

## Development

- Objective checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. While iterating, run one test file with `cargo test --test <name>`, for example `cargo test --test merge`.
- CI runs the checks on macOS, Linux and Windows (`.github/workflows/ci.yml`).
- Tests build temporary git repositories with bare origins, so they need git and never touch your own repositories or config.
- Changes are specified with [OpenSpec](https://github.com/Fission-AI/OpenSpec): proposals and delta specs live in `openspec/changes/`, and the current specs in `openspec/specs/`. Check them with `openspec validate --specs --strict`.
- Packaging: `packaging/` holds the apt, winget, Scoop and AUR scripts, and `packaging/setup.sh` the one-time setup of keys, secrets, the Homebrew tap and GitHub Pages. The Packaging workflow tests apt, winget, Scoop and AUR installs without publishing anything. `release.yml` is generated by `dist generate` and then patched by hand (see its "patched" comments).
- Website: `docs/site/index.html` is published to GitHub Pages by the Site workflow whenever it changes on `main`.
- Releases: `dist plan` shows what a release would build. Pushing a `v*` tag runs `.github/workflows/release.yml` (cargo-dist), which publishes the archives, checksums and installers. The configuration is in `dist-workspace.toml`.

## Contributing

Bug reports, ideas and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to set up, which checks to run and how changes are specified. Good places to start:

- [Discussions](https://github.com/shateelahmed/jef/discussions) for questions and ideas
- [Issues labelled `good first issue`](https://github.com/shateelahmed/jef/labels/good%20first%20issue) for a first contribution
- [Bug report](https://github.com/shateelahmed/jef/issues/new?template=bug_report.yml) if something is wrong

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

MIT. See [LICENSE](LICENSE).

<div align="center"><sub>Made for everyone who has typed <code>git status</code> in ten terminals and lived to tell the tale.</sub></div>
