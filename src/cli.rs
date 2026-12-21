//! The command-line surface (clap derive): global options and every subcommand.
//!
//! `-d`, `-m`, `-j` and `--no-color` are global, so they are accepted before or after the
//! subcommand. Help, usage and option errors come from clap (usage errors exit 2).

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// Run git operations across every first-level git repository of a directory.
#[derive(Debug, Parser)]
#[command(name = "jef", version, about, arg_required_else_help = true)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalArgs,
    #[command(subcommand)]
    pub command: Command,
}

/// Options every command accepts.
#[derive(Debug, Clone, Default, Args)]
pub struct GlobalArgs {
    /// Target directory (overrides the config file and JEF_TARGET_DIR)
    #[arg(short = 'd', long = "directory", value_name = "DIR", global = true)]
    pub directory: Option<PathBuf>,

    /// Only these repositories: -m a,b or -m "a b" or -m a -m b
    #[arg(short = 'm', long = "repo", value_name = "REPOS", global = true, value_parser = record_repo)]
    pub repo: Vec<String>,

    /// Process up to N repositories at once
    #[arg(short = 'j', long = "jobs", value_name = "N", global = true, value_parser = parse_jobs)]
    pub jobs: Option<usize>,

    /// Never colour the output
    #[arg(long = "no-color", global = true)]
    pub no_color: bool,

    /// Never show the progress line on stderr
    #[arg(long = "no-progress", global = true)]
    pub no_progress: bool,
}

impl Cli {
    /// Parse the process arguments (exits on help, version and usage errors). Unlike plain
    /// `Cli::parse`, `-m` values given before and after the subcommand accumulate.
    pub fn parse_args() -> Cli {
        take_repo_values();
        let mut cli = Cli::parse();
        cli.global.repo = in_command_line_order(take_repo_values(), std::env::args_os());
        cli
    }

    /// [`Cli::parse_args`] for an explicit argument list, returning clap's error.
    pub fn try_parse_args<I, T>(args: I) -> Result<Cli, clap::Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let args: Vec<T> = args.into_iter().collect();
        take_repo_values();
        let mut cli = Cli::try_parse_from(args.iter().cloned())?;
        cli.global.repo = in_command_line_order(take_repo_values(), args);
        Ok(cli)
    }
}

thread_local! {
    /// Every `-m` value in command-line order. clap's global arguments do not accumulate across
    /// the parent and subcommand levels (the subcommand's values replace the parent's), so the
    /// value parser records each occurrence here.
    static REPO_VALUES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn record_repo(value: &str) -> Result<String, String> {
    REPO_VALUES.with(|v| v.borrow_mut().push(value.to_string()));
    Ok(value.to_string())
}

fn take_repo_values() -> Vec<String> {
    REPO_VALUES.with(|v| std::mem::take(&mut *v.borrow_mut()))
}

/// Put the recorded `-m` values in the order they were typed (clap parses the parent level's
/// values after the subcommand's). Each value is matched to the first unused `-m X`, `-mX`,
/// `--repo X` or `--repo=X` occurrence in `args`; unmatched values keep their place at the end.
fn in_command_line_order<I, T>(recorded: Vec<String>, args: I) -> Vec<String>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let words: Vec<String> = args
        .into_iter()
        .map(|a| a.into().to_string_lossy().into_owned())
        .collect();
    let mut typed = Vec::new();
    for (i, word) in words.iter().enumerate() {
        if word == "--" {
            break;
        }
        let value = match word.as_str() {
            "-m" | "--repo" => words.get(i + 1).map(String::as_str),
            w => w
                .strip_prefix("--repo=")
                .or_else(|| w.strip_prefix("-m").filter(|v| !v.is_empty())),
        };
        typed.extend(value.map(|v| (i, v.to_string())));
    }
    let mut used = vec![false; typed.len()];
    let mut keyed: Vec<(usize, String)> = recorded
        .into_iter()
        .map(|value| {
            let slot = (0..typed.len()).find(|&k| !used[k] && typed[k].1 == value);
            let position = slot.map_or(usize::MAX, |k| {
                used[k] = true;
                typed[k].0
            });
            (position, value)
        })
        .collect();
    keyed.sort_by_key(|(position, _)| *position);
    keyed.into_iter().map(|(_, value)| value).collect()
}

/// Parse a positive integer for `-j/--jobs`.
pub fn parse_jobs(value: &str) -> Result<usize, String> {
    match value.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => Err(format!("needs a positive integer, got '{value}'")),
    }
}

/// The subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check out a local branch in every repository that has it
    Checkout(CheckoutArgs),
    /// Open the git host's page comparing a branch against a base branch, in every repository
    Compare(CompareArgs),
    /// Delete a branch locally (and optionally on the remote) in every repository
    Delete(DeleteArgs),
    /// Run a command in every repository
    Exec(ExecArgs),
    /// Run 'git fetch --all --prune' in every repository
    Fetch,
    /// Show whether a branch exists locally and on the remote in each repository
    Find(BranchArg),
    /// Merge one branch into another in every repository that has both
    Merge(MergeArgs),
    /// List (and optionally delete) branches already merged into the default branch
    Merged(MergedArgs),
    /// Run each repository's command from the [migrate] table (e.g. its database migration)
    Migrate(MigrateArgs),
    /// Fetch and pull a branch in every repository whose remote has it
    Pull(BranchArg),
    /// Push a branch to origin in every repository that has it locally
    Push(PushArgs),
    /// Rebase one branch onto another in every repository that has both
    Rebase(RebaseArgs),
    /// Stash, pop, clear or list stashes in every repository
    Stash(StashArgs),
    /// Show each repository's branch, origin position, local changes, stashes and operation in progress
    Status(StatusArgs),
    /// Pull the default branch and bring it into every other local branch, in every repository
    Sync(SyncArgs),
    /// Show the currently checked out branch of each repository
    Which(WhichArgs),
    /// Show or change the configuration file
    Config(ConfigArgs),
    /// Print a shell completion script
    Completions(CompletionsArgs),
}

impl Command {
    /// The subcommand's name as typed.
    pub fn name(&self) -> &'static str {
        match self {
            Command::Checkout(_) => "checkout",
            Command::Compare(_) => "compare",
            Command::Delete(_) => "delete",
            Command::Exec(_) => "exec",
            Command::Fetch => "fetch",
            Command::Find(_) => "find",
            Command::Merge(_) => "merge",
            Command::Merged(_) => "merged",
            Command::Migrate(_) => "migrate",
            Command::Pull(_) => "pull",
            Command::Push(_) => "push",
            Command::Rebase(_) => "rebase",
            Command::Stash(_) => "stash",
            Command::Status(_) => "status",
            Command::Sync(_) => "sync",
            Command::Which(_) => "which",
            Command::Config(_) => "config",
            Command::Completions(_) => "completions",
        }
    }

    /// Default for `-j`: the number of CPUs for commands that only read or fetch, else 1.
    pub fn default_jobs(&self) -> usize {
        match self {
            Command::Fetch
            | Command::Find(_)
            | Command::Compare(_)
            | Command::Status(_)
            | Command::Merged(_)
            | Command::Sync(_) => cpus(),
            _ => 1,
        }
    }
}

/// The number of CPUs (at least 1).
pub fn cpus() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// A single branch positional.
#[derive(Debug, Args)]
pub struct BranchArg {
    /// Branch name
    pub branch: String,
}

#[derive(Debug, Args)]
pub struct CheckoutArgs {
    /// Create NEW_BRANCH from BRANCH (the base) and check it out in the repositories you pick
    #[arg(short = 'b', long = "new", value_name = "NEW_BRANCH")]
    pub new: Option<String>,
    /// Branch to check out (with -b: the base of the new branch)
    pub branch: String,
}

#[derive(Debug, Args)]
pub struct DeleteArgs {
    /// Branch to delete
    pub branch: String,
    /// Also delete the remote branch
    #[arg(short = 'r', long = "remote", visible_alias = "delete-remote-branch")]
    pub remote: bool,
    /// Show what would happen without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
    /// Delete without asking for confirmation
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
}

#[derive(Debug, Args)]
pub struct ExecArgs {
    /// Show the command that would run without running it
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
    /// Only repositories that have BRANCH checked out
    #[arg(short = 'b', long = "branch", value_name = "BRANCH")]
    pub branch: Option<String>,
    /// The command: one argument runs through the shell, several run as given
    #[arg(required = true, trailing_var_arg = true, value_name = "COMMAND")]
    pub command: Vec<String>,
}

#[derive(Debug, Args)]
pub struct MergeArgs {
    /// Branch to merge from
    #[arg(required_unless_present = "abort", conflicts_with = "abort")]
    pub source: Option<String>,
    /// Branch to merge into
    #[arg(required_unless_present = "abort", conflicts_with = "abort")]
    pub target: Option<String>,
    /// Abort the merge in progress in every repository that has one
    #[arg(long = "abort")]
    pub abort: bool,
    /// Show what would happen without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
}

#[derive(Debug, Args)]
pub struct MergedArgs {
    /// Only local branches (default: local and remote)
    #[arg(short = 'l', long = "local")]
    pub local: bool,
    /// Only remote (origin) branches
    #[arg(short = 'r', long = "remote")]
    pub remote: bool,
    /// Delete the merged branches after confirmation
    #[arg(short = 'D', long = "delete")]
    pub delete: bool,
    /// With --delete: show what would be deleted without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
    /// With --delete: delete without asking for confirmation
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
    /// With --delete: also delete branches that have no commits of their own
    #[arg(long = "include-empty")]
    pub include_empty: bool,
}

#[derive(Debug, Args)]
pub struct MigrateArgs {
    /// Show the commands that would run without running them
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
    /// Only repositories that have BRANCH checked out
    #[arg(short = 'b', long = "branch", value_name = "BRANCH")]
    pub branch: Option<String>,
}

#[derive(Debug, Args)]
pub struct CompareArgs {
    /// Branch whose changes to show
    pub branch: String,
    /// Branch to compare against (default: default_branch from the config, else each
    /// repository's origin HEAD branch, else main, else master)
    pub base: Option<String>,
    /// Print the URLs without opening them
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
}

#[derive(Debug, Args)]
pub struct PushArgs {
    /// Branch to push
    pub branch: String,
    /// Show what would happen without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
}

#[derive(Debug, Args)]
pub struct RebaseArgs {
    /// Branch to rebase
    pub branch: String,
    /// Branch to rebase onto
    pub onto: String,
    /// Force-push the rebased branch (with lease)
    #[arg(short = 'p', long = "push")]
    pub push: bool,
    /// Show what would happen without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
    /// Rebase without asking for confirmation
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
}

/// `stash [push] [-u] [-n]`, `stash pop`, `stash clear`, `stash list`.
#[derive(Debug, Args)]
pub struct StashArgs {
    #[command(subcommand)]
    pub action: Option<StashCommand>,
    #[command(flatten)]
    pub push: StashPushArgs,
}

impl StashArgs {
    /// The action to run: the subcommand, or `push` with the flags given to `stash` itself.
    /// `-u`/`-n` before another subcommand (`stash -u pop`) is a usage error (exit 2).
    pub fn action(&self) -> crate::error::Result<StashCommand> {
        let push_flags = self.push.include_untracked || self.push.dry_run;
        match &self.action {
            None => Ok(StashCommand::Push(self.push.clone())),
            Some(StashCommand::Push(p)) => Ok(StashCommand::Push(StashPushArgs {
                include_untracked: p.include_untracked || self.push.include_untracked,
                dry_run: p.dry_run || self.push.dry_run,
            })),
            Some(_) if push_flags => Err(crate::error::Error::usage(
                "options of 'stash push' go after the action, e.g. 'jef stash pop -n'",
            )),
            Some(other) => Ok(other.clone()),
        }
    }
}

#[derive(Debug, Clone, Subcommand)]
pub enum StashCommand {
    /// Run 'git stash push' in every repository that has local changes (the default)
    Push(StashPushArgs),
    /// Run 'git stash pop' (the latest stash) in every repository that has one
    Pop(DryRunArg),
    /// Run 'git stash clear' in every repository that has stashes (asks first)
    Clear(StashClearArgs),
    /// List the stashes of every repository (changes nothing)
    List,
}

#[derive(Debug, Clone, Default, Args)]
pub struct StashPushArgs {
    /// Also stash untracked files
    #[arg(short = 'u', long = "include-untracked")]
    pub include_untracked: bool,
    /// Show what would happen without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Args)]
pub struct DryRunArg {
    /// Show what would happen without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Args)]
pub struct StashClearArgs {
    /// Show what would happen without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
    /// Clear without asking for confirmation
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
}

#[derive(Debug, Args)]
pub struct WhichArgs {
    /// Show a dashboard of each repository's branch, status and position against origin (not the same as 'jef status')
    #[arg(short = 's', long = "status")]
    pub status: bool,
}

#[derive(Debug, Args)]
pub struct StatusArgs {
    /// Run 'git fetch --prune origin' in every repository first (default: no network)
    #[arg(short = 'f', long = "fetch")]
    pub fetch: bool,
}

#[derive(Debug, Args)]
pub struct SyncArgs {
    /// Rebase the branches onto the default branch and force-push them (default: merge)
    #[arg(short = 'r', long = "rebase")]
    pub rebase: bool,
    /// Show what would happen without changing anything
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
    /// Sync without asking for confirmation
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
}

#[derive(Debug, Args)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub action: ConfigCommand,
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    /// Print the path of the configuration file
    Path,
    /// Print the effective configuration
    Show,
    /// Open the configuration file in $VISUAL or $EDITOR (created from a template if missing)
    Edit,
    /// Write the configuration file: imports ~/.jef/.env when it exists, else a commented template
    Init {
        /// Overwrite an existing configuration file
        #[arg(long = "force")]
        force: bool,
    },
}

#[derive(Debug, Args)]
pub struct CompletionsArgs {
    /// The shell to generate completions for
    pub shell: clap_complete::Shell,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn jobs_must_be_positive() {
        assert_eq!(parse_jobs("3"), Ok(3));
        assert!(parse_jobs("0").is_err());
        assert!(parse_jobs("-1").is_err());
        assert!(parse_jobs("x").is_err());
    }

    #[test]
    fn repo_values_accumulate_across_levels() {
        let cli =
            Cli::try_parse_args(["jef", "-m", "a", "which", "--repo", "b,c", "-m", "d"]).unwrap();
        assert_eq!(cli.global.repo, ["a", "b,c", "d"]);
        let cli = Cli::try_parse_args(["jef", "which"]).unwrap();
        assert!(cli.global.repo.is_empty());
        let cli = Cli::try_parse_args([
            "jef", "--repo=a", "stash", "-mb", "pop", "-m", "c", "-m", "a",
        ])
        .unwrap();
        assert_eq!(cli.global.repo, ["a", "b", "c", "a"]);
    }

    #[test]
    fn global_options_after_the_subcommand() {
        let cli =
            Cli::try_parse_from(["jef", "which", "-m", "a,b", "--repo", "c", "-j", "2"]).unwrap();
        assert_eq!(cli.global.repo, ["a,b", "c"]);
        assert_eq!(cli.global.jobs, Some(2));
    }

    #[test]
    fn stash_defaults_to_push() {
        let cli = Cli::try_parse_from(["jef", "stash", "-u"]).unwrap();
        match cli.command {
            Command::Stash(s) => {
                assert!(s.action.is_none());
                assert!(matches!(s.action(), Ok(StashCommand::Push(p)) if p.include_untracked));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn stash_push_flags_before_another_action_are_rejected() {
        let parse = |args: &[&str]| match Cli::try_parse_args(args).unwrap().command {
            Command::Stash(s) => s.action(),
            other => panic!("unexpected {other:?}"),
        };
        assert!(
            matches!(parse(&["jef", "stash", "pop", "-n"]), Ok(StashCommand::Pop(d)) if d.dry_run)
        );
        assert!(
            matches!(parse(&["jef", "stash", "-n", "push", "-u"]), Ok(StashCommand::Push(p)) if p.dry_run && p.include_untracked)
        );
        assert_eq!(
            parse(&["jef", "stash", "-u", "pop"])
                .unwrap_err()
                .exit_code(),
            2
        );
        assert!(matches!(
            parse(&["jef", "stash", "-m", "a", "list"]),
            Ok(StashCommand::List)
        ));
    }

    #[test]
    fn exec_takes_the_rest_as_the_command() {
        let cli =
            Cli::try_parse_from(["jef", "exec", "-n", "git", "log", "-1", "--oneline"]).unwrap();
        match cli.command {
            Command::Exec(e) => {
                assert!(e.dry_run);
                assert_eq!(e.command, ["git", "log", "-1", "--oneline"]);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn merge_abort_needs_no_branches() {
        assert!(Cli::try_parse_from(["jef", "merge", "--abort"]).is_ok());
        assert!(Cli::try_parse_from(["jef", "merge", "a"]).is_err());
        assert!(Cli::try_parse_from(["jef", "merge", "a", "b", "--abort"]).is_err());
    }
}
