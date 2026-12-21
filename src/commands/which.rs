//! `jef which`: the checked out branch of each repository, as a borderless table. With `-s`
//! (`--status`) a dashboard instead: a summary of how many repositories are clean, modified or
//! untracked, a bordered table of each one's branch, status and position against origin, and
//! a legend. Nothing is changed and nothing is fetched.
//!
//! This is the reference example of a command built on the core: resolve the workspace first
//! (so target and `-m` errors come before any output), run a job per repository with the
//! parallel runner, then print the result.

use crate::cli::WhichArgs;
use crate::context::Context;
use crate::error::Result;
use crate::git::Git;
use crate::repo_state::{Changes, Operation, OriginSync, StatusClass};
use crate::repos::Repo;
use crate::ui::boxtable::BoxTable;
use crate::ui::charset::{self, Charset};
use crate::ui::color::{self, Style, GREEN, RED, YELLOW};
use crate::ui::report;
use crate::ui::table::{Cell, Table};

/// One repository's row of the dashboard.
struct Project {
    name: String,
    branch: String,
    class: StatusClass,
    sync: OriginSync,
}

/// Run `jef which`.
pub fn run(ctx: &Context, args: &WhichArgs) -> Result<()> {
    if args.status {
        dashboard(ctx)
    } else {
        branches(ctx)
    }
}

/// The default output: a banner and a "Repository  Branch" table.
fn branches(ctx: &Context) -> Result<()> {
    let workspace = ctx.workspace()?;
    report::banner("Target directory", workspace.target.display());
    report::banner("Repositories", ctx.selection_label());

    let branches = ctx.parallel().run(&workspace.repos, |repo, _out| {
        Git::new(&repo.path).branch_label()
    });

    let mut table = Table::new(&["Repository", "Branch"]);
    for (repo, branch) in workspace.repos.iter().zip(branches) {
        table.push(vec![Cell::plain(&repo.name), Cell::styled(branch, GREEN)]);
    }
    println!();
    print!("{}", table.render());
    Ok(())
}

/// The `--status` output.
fn dashboard(ctx: &Context) -> Result<()> {
    let workspace = ctx.workspace()?;
    let projects = ctx
        .parallel()
        .run(&workspace.repos, |repo, _out| read(repo));
    let text = render(
        &workspace.target.display().to_string(),
        &projects,
        charset::current(),
        color::enabled(),
    );
    print!("{text}");
    Ok(())
}

fn read(repo: &Repo) -> Project {
    let git = Git::new(&repo.path);
    let current = git.current_branch();
    let (branch, sync) = match &current {
        Some(branch) => (branch.clone(), OriginSync::read(&git, branch)),
        None => {
            let sha = git.head_short().unwrap_or_else(|| "?".to_string());
            (format!("(detached {sha})"), OriginSync::Unknown)
        }
    };
    Project {
        name: repo.name.clone(),
        branch,
        class: StatusClass::classify(&Changes::read(&git), Operation::read(&git)),
        sync,
    }
}

/// The whole dashboard as text.
fn render(workspace: &str, projects: &[Project], charset: Charset, color: bool) -> String {
    let count = |wanted: &[StatusClass]| {
        projects
            .iter()
            .filter(|p| wanted.contains(&p.class))
            .count()
    };

    let mut table = BoxTable::new(&["PROJECT", "BRANCH", "STATUS", "SYNC"]);
    for project in projects {
        table.push(vec![
            Cell::plain(project.name.as_str()),
            Cell::plain(project.branch.as_str()),
            status_cell(project.class, charset),
            sync_cell(project.sync, charset),
        ]);
    }

    let mut out = String::new();
    out.push_str(&format!("Workspace : {workspace}\n"));
    out.push_str(&format!("Projects  : {}\n", projects.len()));
    out.push_str(&format!("Clean     : {}\n", count(&[StatusClass::Clean])));
    out.push_str(&format!(
        "Modified  : {}\n",
        count(&[StatusClass::Modified, StatusClass::Conflict])
    ));
    out.push_str(&format!(
        "Untracked : {}\n\n",
        count(&[StatusClass::Untracked])
    ));
    out.push_str(&table.render_with(color, charset));
    out.push('\n');
    out.push_str(&legend(charset));
    out.push('\n');
    out
}

/// A symbol (Unicode only), then the word, in the class's colour.
fn status_cell(class: StatusClass, charset: Charset) -> Cell {
    let (symbol, word, style) = match class {
        StatusClass::Clean => ("✓", "Clean", GREEN),
        StatusClass::Modified => ("!", "Modified", YELLOW),
        StatusClass::Untracked => ("?", "Untracked", YELLOW),
        StatusClass::Conflict => ("✗", "Conflict", RED),
    };
    Cell::styled(with_symbol(symbol, word, charset), style)
}

fn sync_cell(sync: OriginSync, charset: Charset) -> Cell {
    let ahead = |n: usize| match charset {
        Charset::Unicode => format!("↑ {n}"),
        Charset::Ascii => format!("Ahead {n}"),
    };
    let behind = |n: usize| match charset {
        Charset::Unicode => format!("↓ {n}"),
        Charset::Ascii => format!("Behind {n}"),
    };
    match sync {
        OriginSync::UpToDate => Cell::styled("Up to date", GREEN),
        OriginSync::Ahead(n) => Cell::styled(ahead(n), YELLOW),
        OriginSync::Behind(n) => Cell::styled(behind(n), YELLOW),
        OriginSync::Diverged {
            ahead: a,
            behind: b,
        } => {
            let separator = if charset == Charset::Unicode {
                " "
            } else {
                ", "
            };
            Cell::styled(format!("{}{separator}{}", ahead(a), behind(b)), YELLOW)
        }
        OriginSync::NoUpstream => Cell::styled("No upstream", YELLOW),
        OriginSync::Unknown => Cell::styled("-", Style::new()),
    }
}

fn with_symbol(symbol: &str, word: &str, charset: Charset) -> String {
    match charset {
        Charset::Unicode => format!("{symbol} {word}"),
        Charset::Ascii => word.to_string(),
    }
}

fn legend(charset: Charset) -> String {
    let items = [
        ("✓", "Clean"),
        ("!", "Modified"),
        ("?", "Untracked"),
        ("✗", "Conflict"),
        ("↑", "Ahead"),
        ("↓", "Behind"),
    ];
    let items: Vec<String> = items
        .iter()
        .map(|(symbol, word)| with_symbol(symbol, word, charset))
        .collect();
    format!("Legend: {}", items.join("  "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(name: &str, branch: &str, class: StatusClass, sync: OriginSync) -> Project {
        Project {
            name: name.to_string(),
            branch: branch.to_string(),
            class,
            sync,
        }
    }

    fn sample() -> Vec<Project> {
        vec![
            project("api", "main", StatusClass::Clean, OriginSync::UpToDate),
            project("web", "dev", StatusClass::Modified, OriginSync::Ahead(2)),
            project(
                "worker",
                "main",
                StatusClass::Untracked,
                OriginSync::Diverged {
                    ahead: 2,
                    behind: 3,
                },
            ),
            project("db", "feat", StatusClass::Conflict, OriginSync::NoUpstream),
        ]
    }

    #[test]
    fn ascii_dashboard() {
        let text = render("/work", &sample(), Charset::Ascii, false);
        let expected = "Workspace : /work\n\
             Projects  : 4\n\
             Clean     : 1\n\
             Modified  : 2\n\
             Untracked : 1\n\n\
             +---------+--------+-----------+-------------------+\n\
             | PROJECT | BRANCH | STATUS    | SYNC              |\n\
             +---------+--------+-----------+-------------------+\n\
             | api     | main   | Clean     | Up to date        |\n\
             | web     | dev    | Modified  | Ahead 2           |\n\
             | worker  | main   | Untracked | Ahead 2, Behind 3 |\n\
             | db      | feat   | Conflict  | No upstream       |\n\
             +---------+--------+-----------+-------------------+\n\n\
             Legend: Clean  Modified  Untracked  Conflict  Ahead  Behind\n";
        assert_eq!(text, expected);
        assert!(text.is_ascii());
    }

    #[test]
    fn unicode_dashboard_rows() {
        let text = render("/work", &sample(), Charset::Unicode, false);
        assert!(text.starts_with("Workspace : /work\n"), "{text}");
        assert!(
            text.contains("│ api     │ main   │ ✓ Clean     │ Up to date  │"),
            "{text}"
        );
        assert!(
            text.contains("│ web     │ dev    │ ! Modified  │ ↑ 2         │"),
            "{text}"
        );
        assert!(text.contains("│ ? Untracked │ ↑ 2 ↓ 3     │"), "{text}");
        assert!(text.contains("│ ✗ Conflict  │ No upstream │"), "{text}");
        assert!(text.ends_with(
            "Legend: ✓ Clean  ! Modified  ? Untracked  ✗ Conflict  ↑ Ahead  ↓ Behind\n"
        ));
    }
}
