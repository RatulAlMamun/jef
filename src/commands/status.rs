//! `jef status: each repository's branch, origin position, local changes, stashes and
//! operation in progress, as one table. Nothing is changed; only `-f` contacts origin.

use std::process::Stdio;

use crate::cli::StatusArgs;
use crate::context::Context;
use crate::error::{Error, Result};
use crate::git::Git;
use crate::repo_state::{Changes, Operation, OriginSync};
use crate::repos::Repo;
use crate::ui::color::{Style, GREEN, RED, YELLOW};
use crate::ui::report;
use crate::ui::table::{Cell, Table};

/// One repository's row, as plain text (the table adds the colours).
struct Row {
    name: String,
    branch: String,
    origin: String,
    changes: String,
    stashes: String,
    state: String,
    fetch_failed: bool,
}

/// Run `jef status`.
pub fn run(ctx: &Context, args: &StatusArgs) -> Result<()> {
    let workspace = ctx.workspace()?;
    report::banner("Target directory", workspace.target.display());
    report::banner("Repositories", ctx.selection_label());
    report::banner("Fetch", args.fetch);

    let rows = ctx
        .parallel()
        .run(&workspace.repos, |repo, _out| status_row(repo, args.fetch));
    print!("\n{}", table(&rows).render());

    let total = rows.len();
    let with_changes = rows.iter().filter(|r| r.changes != "clean").count();
    let not_up_to_date = rows.iter().filter(|r| r.origin != "up to date").count();
    let in_progress = rows.iter().filter(|r| !r.state.is_empty()).count();
    let noun = if total == 1 {
        "repository"
    } else {
        "repositories"
    };
    println!(
        "\nTotal: {total} {noun}, {with_changes} with changes, {not_up_to_date} not up to date, {in_progress} in progress"
    );

    let failed = rows.iter().filter(|r| r.fetch_failed).count();
    if failed > 0 {
        return Err(Error::RepoFailures(failed));
    }
    Ok(())
}

fn status_row(repo: &Repo, fetch: bool) -> Row {
    let git = Git::new(&repo.path);
    let fetch_failed = fetch && !fetch_quietly(&git);

    let (branch, mut origin) = match git.current_branch() {
        Some(branch) => {
            let origin = origin_text(OriginSync::read(&git, &branch));
            (branch, origin)
        }
        None => {
            let sha = git.head_short().unwrap_or_else(|| "?".to_string());
            (format!("(detached {sha})"), "-".to_string())
        }
    };
    if fetch_failed {
        origin = "fetch failed".to_string();
    }

    let Changes {
        conflicted,
        changed,
        untracked,
    } = Changes::read(&git);
    let mut parts = Vec::new();
    if conflicted > 0 {
        parts.push(format!("{conflicted} conflicted"));
    }
    if changed > 0 {
        parts.push(format!("{changed} changed"));
    }
    if untracked > 0 {
        parts.push(format!("{untracked} untracked"));
    }
    let changes = if parts.is_empty() {
        "clean".to_string()
    } else {
        parts.join(", ")
    };

    let stash_count = git.stash_count();
    let stashes = if stash_count > 0 {
        stash_count.to_string()
    } else {
        "-".to_string()
    };

    Row {
        name: repo.name.clone(),
        branch,
        origin,
        changes,
        stashes,
        state: Operation::read(&git).label().to_string(),
        fetch_failed,
    }
}

/// `git fetch --prune --quiet origin` with its output discarded; false when it failed.
fn fetch_quietly(git: &Git) -> bool {
    git.command(["fetch", "--prune", "--quiet", "origin"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// The Origin column for a position against the remote-tracking ref.
fn origin_text(sync: OriginSync) -> String {
    match sync {
        OriginSync::UpToDate => "up to date".to_string(),
        OriginSync::Ahead(ahead) => format!("ahead {ahead}"),
        OriginSync::Behind(behind) => format!("behind {behind}"),
        OriginSync::Diverged { ahead, behind } => format!("ahead {ahead}, behind {behind}"),
        OriginSync::NoUpstream => "not on origin".to_string(),
        OriginSync::Unknown => "-".to_string(),
    }
}

fn table(rows: &[Row]) -> Table {
    let mut table = Table::new(&[
        "Repository",
        "Branch",
        "Origin",
        "Changes",
        "Stashes",
        "State",
    ]);
    for row in rows {
        table.push(vec![
            Cell::plain(row.name.as_str()),
            Cell::plain(row.branch.as_str()),
            Cell::styled(row.origin.as_str(), origin_style(&row.origin)),
            changes_cell(&row.changes),
            Cell::styled(
                row.stashes.as_str(),
                if row.stashes == "-" {
                    Style::new()
                } else {
                    YELLOW
                },
            ),
            Cell::styled(
                row.state.as_str(),
                if row.state.is_empty() {
                    Style::new()
                } else {
                    RED
                },
            ),
        ]);
    }
    table
}

fn origin_style(origin: &str) -> Style {
    match origin {
        "up to date" => GREEN,
        "fetch failed" => RED,
        "-" => Style::new(),
        _ => YELLOW,
    }
}

/// "clean" in green; conflicted counts in red, the rest in yellow.
fn changes_cell(changes: &str) -> Cell {
    if changes == "clean" {
        return Cell::styled(changes, GREEN);
    }
    if changes.contains("conflicted") {
        let (first, rest) = match changes.find(',') {
            Some(i) => (&changes[..i], &changes[i..]),
            None => (changes, ""),
        };
        return Cell::spans([(first.to_string(), RED), (rest.to_string(), YELLOW)]);
    }
    Cell::styled(changes, YELLOW)
}
