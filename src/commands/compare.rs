//! `jef compare <branch> [base]`: open the git host's page comparing `branch` against `base` in
//! every repository whose origin has both branches (`-n` prints the URLs instead). Without
//! `base`: `default_branch` from the config, else each repository's origin HEAD branch, else
//! `main` when origin has it, else `master`. One `git ls-remote` per repository; the lookups
//! run in parallel and the browser is opened afterwards, in repository order.

use std::collections::BTreeMap;

use crate::cli::CompareArgs;
use crate::context::Context;
use crate::error::Result;
use crate::forge;
use crate::git::{check_branch_name, Git};
use crate::out::Out;
use crate::parallel::{Counts, Outcome};
use crate::repos::Repo;
use crate::ui::{browser, report};

/// What one repository's lookup found.
enum Plan {
    /// Open this URL.
    Open(String),
    /// Nothing to open, and why.
    Skip(String),
    /// The lookup itself failed, and why.
    Fail(String),
}

/// Run `jef compare`.
pub fn run(ctx: &Context, args: &CompareArgs) -> Result<()> {
    let branch = args.branch.as_str();
    check_branch_name(branch)?;
    let base = args
        .base
        .clone()
        .or_else(|| ctx.config.default_branch.clone())
        .filter(|b| !b.is_empty());
    if let Some(base) = &base {
        check_branch_name(base)?;
    }
    let workspace = ctx.workspace()?;
    report::banner("Target directory", workspace.target.display());
    report::banner("Repositories", ctx.selection_label());
    report::banner("Branch", branch);
    report::banner(
        "Compared against",
        base.as_deref()
            .unwrap_or("each repository's default branch"),
    );
    report::banner("Dry run", args.dry_run);

    let forges = &ctx.config.forges;
    let plans = ctx.parallel().run(&workspace.repos, |repo, _out| {
        plan(repo, branch, base.as_deref(), forges)
    });

    let mut counts = Counts::default();
    for (repo, plan) in workspace.repos.iter().zip(plans) {
        let mut out = Out::streaming();
        report::repo_header(&mut out, &repo.name);
        let outcome = match plan {
            Plan::Skip(reason) => {
                out.line(format!("Skipped: {reason}"));
                Outcome::Skipped
            }
            Plan::Fail(reason) => {
                out.line(reason);
                Outcome::Failed
            }
            Plan::Open(url) if args.dry_run => {
                out.line(format!("Would open {url}"));
                Outcome::Done
            }
            Plan::Open(url) => match browser::open(&url) {
                Ok(()) => {
                    out.line(format!("Opened {url}"));
                    Outcome::Done
                }
                Err(e) => {
                    out.line(format!("Could not open {url}: {e}"));
                    Outcome::Failed
                }
            },
        };
        counts.add(outcome);
    }
    report::finish(&counts)
}

/// Find the base, check origin has both branches and build the URL.
fn plan(repo: &Repo, branch: &str, base: Option<&str>, forges: &BTreeMap<String, String>) -> Plan {
    let git = Git::new(&repo.path);
    // the raw setting: `git remote get-url` would apply url.<base>.insteadOf rewriting
    let Some(remote) = git
        .stdout(["config", "--get", "remote.origin.url"])
        .filter(|u| !u.is_empty())
    else {
        return Plan::Skip("no origin remote".to_string());
    };
    let web = match forge::web(&remote) {
        Ok(web) => web,
        Err(e) => return Plan::Skip(e.to_string()),
    };
    let kind = match forge::kind(&web.host, forges) {
        Ok(kind) => kind,
        Err(e) => return Plan::Skip(e.to_string()),
    };

    let mut refs = vec![format!("refs/heads/{branch}")];
    match base {
        Some(base) => refs.push(format!("refs/heads/{base}")),
        None => refs.extend([
            "HEAD".to_string(),
            "refs/heads/main".to_string(),
            "refs/heads/master".to_string(),
        ]),
    }
    let mut ls_args = vec!["ls-remote".to_string(), "--symref".to_string()];
    ls_args.push("origin".to_string());
    ls_args.extend(refs);
    let listing = match git.output(&ls_args) {
        Ok(out) if out.success => out.stdout,
        _ => return Plan::Fail("Could not reach origin".to_string()),
    };
    let heads = remote_heads(&listing);

    let base = match base {
        Some(base) => base.to_string(),
        None => match default_base(&git, &listing, &heads) {
            Some(base) => base,
            None => {
                return Plan::Skip(
                    "origin has no default branch (no HEAD, main or master)".to_string(),
                )
            }
        },
    };
    if !heads.iter().any(|h| h == branch) {
        return Plan::Skip(format!("{branch} is not on origin"));
    }
    if base == branch {
        return Plan::Skip(format!(
            "{branch} is the branch it would be compared against"
        ));
    }
    if !heads.contains(&base) {
        return Plan::Skip(format!("{base} is not on origin"));
    }
    Plan::Open(forge::compare_url(&web, kind, branch, &base))
}

/// The branch names in `git ls-remote` output.
fn remote_heads(listing: &str) -> Vec<String> {
    listing
        .lines()
        .filter_map(|line| line.split('\t').nth(1))
        .filter_map(|r| r.strip_prefix("refs/heads/"))
        .map(str::to_string)
        .collect()
}

/// The repository's default branch: the local origin/HEAD, else origin's HEAD from the
/// listing, else `main`, else `master` (whichever origin has).
fn default_base(git: &Git, listing: &str, heads: &[String]) -> Option<String> {
    let local = git
        .stdout([
            "symbolic-ref",
            "--quiet",
            "--short",
            "refs/remotes/origin/HEAD",
        ])
        .and_then(|r| r.strip_prefix("origin/").map(str::to_string))
        .filter(|r| !r.is_empty());
    let remote_head = || {
        listing.lines().find_map(|line| {
            let (target, name) = line.strip_prefix("ref: ")?.split_once('\t')?;
            (name == "HEAD")
                .then(|| target.strip_prefix("refs/heads/").map(str::to_string))
                .flatten()
        })
    };
    let has = |name: &str| heads.iter().any(|h| h == name);
    local.or_else(remote_head).or_else(|| {
        ["main", "master"]
            .into_iter()
            .find(|b| has(b))
            .map(str::to_string)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = "ref: refs/heads/trunk\tHEAD\n\
        1111111111111111111111111111111111111111\tHEAD\n\
        2222222222222222222222222222222222222222\trefs/heads/feature/x\n\
        3333333333333333333333333333333333333333\trefs/heads/master\n";

    #[test]
    fn heads_from_listing() {
        assert_eq!(remote_heads(LISTING), ["feature/x", "master"]);
    }
}
