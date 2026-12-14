//! `jef compare <branch> [base]`: the branch-compare spec scenarios.

mod common;

use common::{stdout_of, Fixture, REPOS};

/// Make `repo`'s raw origin URL `url` while git still reaches the local bare origin
/// (url.<origin>.insteadOf rewrites it for fetches and ls-remote).
fn web_origin(f: &Fixture, repo: &str, url: &str) {
    let origin = f.origin(repo);
    let key = format!("url.{}.insteadOf", origin.to_str().unwrap());
    f.git_in(repo, &["config", key.as_str(), url]);
    f.git_in(repo, &["remote", "set-url", "origin", url]);
}

/// Every repository on GitHub as acme/<name>.
fn github_fixture() -> Fixture {
    let f = Fixture::new();
    for name in REPOS {
        web_origin(&f, name, &format!("https://github.com/acme/{name}.git"));
    }
    f
}

fn push_branch(f: &Fixture, repo: &str, branch: &str) {
    f.add_local_branch(repo, branch);
    f.git_in(repo, &["push", "-q", "origin", branch]);
}

#[test]
fn dry_run_prints_urls_for_repositories_with_both_branches() {
    let f = github_fixture();
    push_branch(&f, "alpha", "feature/login");
    push_branch(&f, "beta", "feature/login");
    let out = f
        .jef(&["compare", "feature/login", "main", "-n"])
        .output()
        .unwrap();
    let stdout = stdout_of(&out);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains(
        "Working directory alpha\nWould open https://github.com/acme/alpha/compare/main...feature/login"
    ));
    assert!(stdout.contains("Would open https://github.com/acme/beta/compare/main...feature/login"));
    assert!(stdout.contains("Working directory gamma\nSkipped: feature/login is not on origin"));
    assert!(
        stdout.contains("Summary: 2 done, 0 failed, 1 skipped"),
        "{stdout}"
    );
}

#[test]
fn base_defaults_to_configured_default_branch() {
    let f = github_fixture();
    f.write_config(&format!(
        "target_dir = {}\nskip_dirs = [\"skipme\"]\ndefault_branch = \"develop\"\n",
        common::toml_string(&f.ws)
    ));
    push_branch(&f, "alpha", "develop");
    push_branch(&f, "alpha", "feature");
    push_branch(&f, "beta", "feature");
    let out = f
        .jef(&["compare", "feature", "-n", "-m", "alpha,beta"])
        .output()
        .unwrap();
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("Would open https://github.com/acme/alpha/compare/develop...feature"),
        "{stdout}"
    );
    assert!(
        stdout.contains("Skipped: develop is not on origin"),
        "{stdout}"
    );
    assert!(stdout.contains("Compared against: develop"), "{stdout}");
}

#[test]
fn base_falls_back_to_origin_head_then_main_then_master() {
    let f = github_fixture();
    f.write_config(&format!(
        "target_dir = {}\nskip_dirs = [\"skipme\"]\n",
        common::toml_string(&f.ws)
    ));
    for name in REPOS {
        push_branch(&f, name, "feature");
        push_branch(&f, name, "master");
        // no local origin/HEAD, so origin is asked
        f.git_in(name, &["remote", "set-head", "origin", "-d"]);
    }
    // alpha: origin HEAD points at master
    f.git(
        &f.origin("alpha"),
        &["symbolic-ref", "HEAD", "refs/heads/master"],
    );
    // beta: origin HEAD dangles, main and master exist: main
    f.git(
        &f.origin("beta"),
        &["symbolic-ref", "HEAD", "refs/heads/gone"],
    );
    // gamma: origin HEAD dangles and there is no main: master
    f.git(
        &f.origin("gamma"),
        &["symbolic-ref", "HEAD", "refs/heads/gone"],
    );
    f.git(&f.origin("gamma"), &["update-ref", "-d", "refs/heads/main"]);

    let out = f.jef(&["compare", "feature", "-n"]).output().unwrap();
    let stdout = stdout_of(&out);
    assert!(stdout.contains("Compared against: each repository's default branch"));
    for (repo, base) in [("alpha", "master"), ("beta", "main"), ("gamma", "master")] {
        let url = format!("Would open https://github.com/acme/{repo}/compare/{base}...feature");
        assert!(stdout.contains(&url), "{repo}: {stdout}");
    }
}

#[test]
fn unknown_host_is_skipped_until_named_in_forges() {
    let f = Fixture::new();
    web_origin(&f, "alpha", "git@git.example.com:team/alpha.git");
    push_branch(&f, "alpha", "feature");
    let out = f
        .jef(&["compare", "feature", "main", "-n", "-m", "alpha"])
        .output()
        .unwrap();
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("Skipped: unknown git host git.example.com"),
        "{stdout}"
    );
    assert!(stdout.contains("forges"), "{stdout}");

    f.write_config(&format!(
        "target_dir = {}\nskip_dirs = [\"skipme\"]\n[forges]\n\"git.example.com\" = \"gitlab\"\n",
        common::toml_string(&f.ws)
    ));
    let out = f
        .jef(&["compare", "feature", "main", "-n", "-m", "alpha"])
        .output()
        .unwrap();
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("Would open https://git.example.com/team/alpha/-/compare/main...feature"),
        "{stdout}"
    );
}

#[test]
fn local_origin_is_skipped() {
    let f = Fixture::new();
    push_branch(&f, "alpha", "feature");
    let out = f
        .jef(&["compare", "feature", "main", "-n", "-m", "alpha"])
        .output()
        .unwrap();
    let stdout = stdout_of(&out);
    assert_eq!(out.status.code(), Some(0));
    assert!(stdout.contains("is not on a web host"), "{stdout}");
}

#[test]
fn same_branch_is_skipped() {
    let f = github_fixture();
    let out = f
        .jef(&["compare", "main", "main", "-n", "-m", "alpha"])
        .output()
        .unwrap();
    assert!(stdout_of(&out).contains("Skipped: main is the branch it would be compared against"));
}

#[test]
fn invalid_branch_name_is_a_usage_error() {
    let f = github_fixture();
    let out = f.jef(&["compare", "", "-n"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn parallel_output_matches_serial() {
    let f = github_fixture();
    push_branch(&f, "alpha", "feature");
    push_branch(&f, "gamma", "feature");
    let one = f
        .jef(&["compare", "feature", "-n", "-j", "1"])
        .output()
        .unwrap();
    let four = f
        .jef(&["compare", "feature", "-n", "-j", "4"])
        .output()
        .unwrap();
    assert_eq!(stdout_of(&one), stdout_of(&four));
}

#[cfg(unix)]
mod browser {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn opens_each_url_with_jef_browser() {
        let f = github_fixture();
        push_branch(&f, "alpha", "feature");
        push_branch(&f, "beta", "feature");
        let log = f.root.join("opened.txt");
        let script = f.root.join("browser.sh");
        fs::write(
            &script,
            format!("#!/bin/sh\nprintf '%s\\n' \"$1\" >> '{}'\n", log.display()),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();

        let out = f
            .jef(&["compare", "feature", "main"])
            .env("JEF_BROWSER", &script)
            .output()
            .unwrap();
        let stdout = stdout_of(&out);
        assert_eq!(out.status.code(), Some(0), "{stdout}");
        assert!(stdout.contains("Opened https://github.com/acme/alpha/compare/main...feature"));
        assert_eq!(
            fs::read_to_string(&log).unwrap(),
            "https://github.com/acme/alpha/compare/main...feature\n\
             https://github.com/acme/beta/compare/main...feature\n"
        );
    }

    #[test]
    fn failing_browser_is_a_failure() {
        let f = github_fixture();
        push_branch(&f, "alpha", "feature");
        let out = f
            .jef(&["compare", "feature", "main", "-m", "alpha"])
            .env("JEF_BROWSER", "false")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(3));
        assert!(stdout_of(&out).contains("Could not open"));
    }
}
