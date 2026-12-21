//! jef: run git operations across every first-level git repository of a target directory.
//!
//! The binary (src/main.rs) parses the command line ([`cli`]), and [`commands::dispatch`] runs
//! the subcommand. The core modules are shared by every command: configuration ([`config`]),
//! repository discovery ([`repos`]), git ([`git`]), the parallel runner ([`parallel`],
//! writing through [`out::Out`]) and terminal output ([`ui`]).

pub mod cli;
pub mod commands;
pub mod config;
pub mod context;
pub mod error;
pub mod forge;
pub mod git;
pub mod out;
pub mod parallel;
pub mod repo_state;
pub mod repos;
pub mod ui;

pub use error::{Error, Result};
