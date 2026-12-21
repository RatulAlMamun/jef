//! One module per subcommand, each with a `run` function, and the dispatcher.

pub mod checkout;
pub mod compare;
pub mod completions;
pub mod config;
pub mod delete;
pub mod exec;
pub mod fetch;
pub mod find;
pub mod merge;
pub mod merged;
pub mod migrate;
pub mod pull;
pub mod push;
pub mod rebase;
pub mod stash;
pub mod status;
pub mod sync;
pub mod which;

use crate::cli::{Cli, Command};
use crate::context::Context;
use crate::error::Result;

/// Run the parsed command line.
pub fn dispatch(cli: &Cli) -> Result<()> {
    let ctx = || Context::load(&cli.global, cli.command.default_jobs());
    match &cli.command {
        Command::Config(args) => config::run(&cli.global, args),
        Command::Completions(args) => completions::run(args),
        Command::Checkout(args) => checkout::run(&ctx()?, args),
        Command::Compare(args) => compare::run(&ctx()?, args),
        Command::Delete(args) => delete::run(&ctx()?, args),
        Command::Exec(args) => exec::run(&ctx()?, args),
        Command::Fetch => fetch::run(&ctx()?),
        Command::Find(args) => find::run(&ctx()?, args),
        Command::Merge(args) => merge::run(&ctx()?, args),
        Command::Merged(args) => merged::run(&ctx()?, args),
        Command::Migrate(args) => migrate::run(&ctx()?, args),
        Command::Pull(args) => pull::run(&ctx()?, args),
        Command::Push(args) => push::run(&ctx()?, args),
        Command::Rebase(args) => rebase::run(&ctx()?, args),
        Command::Stash(args) => stash::run(&ctx()?, args),
        Command::Status(args) => status::run(&ctx()?, args),
        Command::Sync(args) => sync::run(&ctx()?, args),
        Command::Which(args) => which::run(&ctx()?, args),
    }
}
