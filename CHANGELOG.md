# Changelog

All notable changes to jef are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

### Added

- `jef which -s` (`--status`) prints a dashboard instead of the branch table: a summary of how many repositories are clean, modified or untracked, a bordered table of each repository's branch, status and position against origin (`SYNC`), and a legend. Borders and symbols (`✓ ! ? ✗ ↑ ↓`) are Unicode only on a terminal that can show them; otherwise the same dashboard is printed in plain ASCII with words instead of symbols. `jef which` without the option is unchanged, and neither form makes network calls.

## 1.1.0 - 2026-12-14

### Added

- `jef compare <branch> [base]` opens the git host's compare page (GitHub, GitLab or Bitbucket) for the branch in every repository whose origin has both branches; `-n` prints the URLs. A new `[forges]` config table names the kind of self-hosted servers, and `JEF_BROWSER` picks the program that opens URLs.
- An Agent Skill (`skills/jef/SKILL.md`) that teaches AI coding agents to use jef safely: read-only commands first, `--dry-run` before changes, and `--yes` only after the user approves.

## 1.0.0 - 2026-11-30

First release. jef is now a single binary for macOS, Linux and Windows, rewritten in Rust from the earlier bash scripts. The bash version stays available on the `bash` branch.

### Install

- Homebrew: `brew install shateelahmed/tap/jef`
- apt: add `https://shateelahmed.github.io/jef/apt` (see the README), then `sudo apt install jef`
- Scoop: `scoop bucket add shateelahmed https://github.com/shateelahmed/scoop-bucket`, then `scoop install jef`
- winget: `winget install ShateelAhmed.jef` (once Microsoft has reviewed the package, usually a few days after the release)
- macOS and Linux script: `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/shateelahmed/jef/releases/latest/download/jef-installer.sh | sh`
- Windows script: `powershell -ExecutionPolicy Bypass -c "irm https://github.com/shateelahmed/jef/releases/latest/download/jef-installer.ps1 | iex"`
- crates.io: `cargo install jef --locked`

### Commands

- Branches: `checkout`, `delete`, `find`, `merge` (with `--abort`), `merged`, `pull`, `push`, `rebase`, `sync` and `which`.
- Repositories: `fetch`, `status`, `stash` (`push`, `pop`, `clear`, `list`), `exec` and `migrate`.
- Setup: `config` (`path`, `show`, `edit`, `init`) and `completions` for bash, zsh, fish, PowerShell and elvish.

### Highlights

- `-d`, `-m` and `-j` work with every command. `-m` takes several repositories (`-m a,b`, `-m "a b"` or `-m a -m b`).
- Commands that only read or fetch run across repositories in parallel by default. Output is always printed in repository order, with stdout and stderr kept in the order they were written.
- A progress line on stderr (spinner, bar and the repositories being worked on) while commands run; `--no-progress` turns it off.
- Settings live in one TOML file: `~/.config/jef/config.toml` (`%APPDATA%\jef\config.toml` on Windows), or the path in `JEF_CONFIG`.
- Commands that change something offer `--dry-run`, and the ones that ask first accept `--yes`.
- Exit codes: 0 success, 1 configuration error or declined, 2 usage error or no terminal to ask on, 3 a repository failed.

### Moving from the bash version

- Run `jef config init` once. It turns `~/.jef/.env` into the new config file, including `MIGRATE_CMDS`, which becomes the `[migrate]` table.
- Then delete `~/.jef` and the line in your shell rc file that added `~/.jef/commands` to `PATH`.
- The stash flags are now subcommands: `jef stash pop`, `jef stash clear` and `jef stash list`.
- Errors go to stderr with an `error:` prefix, and an unknown command exits 2.
