---
name: jef
description: Run git operations across many repositories at once with the jef CLI. Use when the user works in a folder of side-by-side git repositories (microservices, a multi-repo project) and wants to see their status or branches, find a branch, check out, create, pull, push, merge, rebase, sync, stash or delete branches everywhere, clean up merged branches, or run a command in every repository.
license: MIT
compatibility: Needs the jef binary (1.0 or later) and git on PATH.
metadata:
  homepage: https://github.com/shateelahmed/jef
---

# jef: git across many repositories

jef runs git operations in every first-level git repository of one directory (the *target directory*). Each repository is a directory with a `.git` entry; they are processed in name order and the output is always printed in that order.

Before using jef, check it is installed: `jef --version`. If it is missing, tell the user how to install it (`brew install shateelahmed/tap/jef`, `cargo install jef --locked`, or see https://github.com/shateelahmed/jef#installation) rather than installing it yourself unprompted.

## Rules for agents

1. **Start read-only.** `jef status`, `jef which`, `jef find <branch>`, `jef merged` (without `-D`), `jef stash list` and `jef config show` change no branches or files (`jef merged` and `jef status -f` fetch from origin first). Use them to understand the workspace before changing it.
2. **Dry-run first.** `push`, `merge`, `rebase`, `sync`, `delete`, `merged -D`, `stash`, `exec` and `migrate` accept `-n` / `--dry-run`. Run them with `-n`, show the user the plan, and only then run them for real. `checkout`, `pull` and `fetch` have no dry run: check with `jef find <branch>` and `jef status` first.
3. **You have no terminal, so prompts can't be answered.** Commands that ask before deleting or rewriting history (`delete`, `merged -D`, `rebase`, `sync`, `stash clear`) stop with exit 2 unless `-y` / `--yes` is given. Only add `-y` after the user has approved that exact dry-run plan. Never add `-y` on your own initiative.
4. **Narrow the scope with `-m`** when the user means specific repositories: `-m api,web`, `-m "api web"` or `-m api -m web` (directory names). An unknown name is a usage error before anything runs.
5. **Know which directory you are working on.** `jef config show` prints the effective `target_dir`; use `-d <dir>` to work on another directory.
6. **Read the exit code.** `0` success; `1` configuration or target-directory problem, missing setting, or declined prompt; `2` usage error (bad option, unknown `-m` name, invalid branch name, prompt without a terminal and without `--yes`); `3` at least one repository failed (the per-repository output and the `Summary:` line say which).

The progress line and colours are switched off automatically when output is not a terminal, so the output is plain text. `--no-color` and `--no-progress` force that anyway.

## Global options

These go before or after the command:

- `-d, --directory DIR`: target directory (overrides the config file and `JEF_TARGET_DIR`).
- `-m, --repo REPOS`: only these repositories.
- `-j, --jobs N`: repositories processed at once. Default: number of CPUs for `fetch`, `find`, `compare`, `status`, `merged` and `sync`; 1 for the rest.
- `--no-color`, `--no-progress`, `-h, --help`, `-V, --version`.

## Commands

| Command | What it does | Changes things? |
|---|---|---|
| `jef status [-f]` | Branch, position against origin, local changes, stashes and merge/rebase/cherry-pick in progress, per repository. `-f` fetches first (otherwise no network). | No |
| `jef which [-s]` | The checked-out branch of each repository. `-s` shows a dashboard instead: counts of clean, modified and untracked repositories, and each one's branch, status and position against origin (no network). | No |
| `jef find <branch>` | Whether `<branch>` exists locally and on origin, per repository. | No |
| `jef fetch` | `git fetch --all --prune` everywhere. | Remote-tracking refs only |
| `jef pull <branch>` | Fetch and pull `<branch>` where origin has it. | Yes |
| `jef push <branch> [-n]` | Push `<branch>` to origin where it exists locally; skips repositories with nothing to push. | Yes |
| `jef checkout <branch>` | Check out `<branch>` where it exists locally. | Yes |
| `jef checkout -b <new> <base> -m <repos>` | Create `<new>` from `<base>` and check it out. Without `-m` it opens a picker that needs a terminal, so as an agent always pass `-m` (exit 2 otherwise). | Yes |
| `jef merge <source> <target> [-n]` | Merge `<source>` into `<target>` where both exist. | Yes |
| `jef merge --abort [-n]` | Abort the merge in progress wherever there is one. | Yes |
| `jef rebase <branch> <onto> [-p] [-n] [-y]` | Rebase `<branch>` onto `<onto>` where both exist; a failed rebase is aborted and leaves that repository unchanged. `-p` force-pushes with `--force-with-lease`. Asks first. | Yes, rewrites history |
| `jef sync [-r] [-n] [-y]` | Pull the default branch, bring it into every other local branch (merge, or rebase with `-r`), then push branches that are on origin (`-r` force-pushes with lease). Asks first. Needs `default_branch`. | Yes |
| `jef compare <branch> [base] [-n]` | Open a browser tab with the git host's compare page (changes in `<branch>` against `base`) wherever origin has both branches. `base` defaults to `default_branch`, else origin's HEAD branch, else main, else master. `-n` prints the URLs. Self-hosted servers whose name doesn't say github/gitlab/bitbucket need a `[forges]` entry. Use `-n` unless the user asked for tabs to open. | Opens browser tabs |
| `jef delete <branch> [-r] [-n] [-y]` | Delete the local branch; `-r` also deletes it on origin. Refuses the default branch. Asks first. | Yes, destructive |
| `jef merged [-l\|-r]` | List branches already merged into `default_branch` (local and origin by default). Protected branches are never listed. Fetches origin first. Needs `default_branch`. | No |
| `jef merged -D [-n] [-y] [--include-empty]` | Delete those merged branches. `--include-empty` also deletes branches with no commits of their own. Asks first. | Yes, destructive |
| `jef stash [push] [-u] [-n]` | Stash local changes where there are any; `-u` includes untracked files. | Yes |
| `jef stash pop [-n]` | Pop the latest stash where there is one. | Yes |
| `jef stash clear [-n] [-y]` | Drop all stashes. Asks first. | Yes, destructive |
| `jef stash list` | List stashes. | No |
| `jef exec [-n] [-b BRANCH] <command>...` | Run a command in each repository. One argument runs through the shell (`sh -c`, or `cmd /C` on Windows); several run as given. `-b` limits it to repositories with `BRANCH` checked out. `JEF_REPO` holds the repository name. | Whatever the command does |
| `jef migrate [-n] [-b BRANCH]` | Run each repository's command from the `[migrate]` config table (for example a database migration); repositories without one are skipped. | Whatever the commands do |
| `jef config path\|show\|init\|edit` | Print the config path, print the effective config, write a config file, or open it in `$EDITOR`. | `init`/`edit` write the config |

Options of `stash push` go after the action: write `jef stash push -u`, not `jef stash -u pop`.

Most commands print a header block, a `Working directory <name>` section per repository, and a final `Summary: N done, N failed, N skipped` line. Read the per-repository sections to tell the user which repositories were skipped or failed and why.

## Configuration

The config file is TOML; `jef config path` prints where it is (`JEF_CONFIG` overrides the path). Every key is optional:

```toml
target_dir = "~/code"                         # JEF_TARGET_DIR and -d override it
default_branch = "main"                       # needed by sync, merged and delete
protected_branches = ["dev", "qa", "release/*"]  # merged never lists or deletes these
skip_dirs = ["archived"]                      # directories every command ignores

[migrate]                                     # commands for jef migrate, by directory name
order-service = "docker exec order-app php artisan migrate --force"

[forges]                                      # git host kind for jef compare, by host name
"git.example.com" = "gitlab"
```

If a command fails with exit 1 because `default_branch` or `[migrate]` is missing, tell the user which key to add rather than editing their config without asking.

## Recipes

Workspace overview:
```sh
jef status -f
```

Start a feature branch in two services:
```sh
jef find feature/login                     # make sure it doesn't exist yet
jef checkout -b feature/login main -m api,web
```

Switch everything to an existing branch, then update it:
```sh
jef find feature/login
jef checkout feature/login
jef pull feature/login
```

Bring every branch up to date with the default branch (after the user approves the plan):
```sh
jef sync -n
jef sync -y
```

Clean up merged branches (after the user approves the list):
```sh
jef merged
jef merged -D -n
jef merged -D -y
```

Run something everywhere:
```sh
jef exec "git log -1 --oneline"
jef exec -b main -- npm test
```

For anything not covered here, `jef <command> --help` is authoritative.
