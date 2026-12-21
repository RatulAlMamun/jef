//! `jef which`: banner and a "Repository  Branch" table of the target's repositories, and with
//! `-s`/`--status` the dashboard: summary counts, a bordered table of branch, status and
//! position against origin, and a legend. The fixture runs with `TERM=dumb`, so the dashboard
//! is ASCII by default; Unicode is asked for explicitly.

mod common;

use common::{stdout_of, Fixture};
use predicates::prelude::*;

/// The cells of `name`'s row of the dashboard table, in the ASCII form.
fn cells(stdout: &str, name: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_string())
                .collect::<Vec<_>>()
        })
        .find(|cells| cells.first().map(String::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no row for {name} in:\n{stdout}"))
}

/// The output of `jef which --status` with these extra arguments.
fn status(f: &Fixture, args: &[&str]) -> String {
    let mut full = vec!["which", "--status"];
    full.extend_from_slice(args);
    stdout_of(&f.jef(&full).assert().success().get_output().clone())
}

/// The summary line `label` of the dashboard, e.g. "Clean     : 3".
fn summary(stdout: &str, label: &str) -> String {
    stdout
        .lines()
        .find(|line| line.starts_with(label))
        .unwrap_or_else(|| panic!("no {label} line in:\n{stdout}"))
        .to_string()
}

/// A dashboard run that asks for the Unicode form, on any platform.
fn unicode(f: &Fixture, args: &[&str]) -> String {
    let out = f
        .jef(args)
        .env("TERM", "xterm")
        .env("LANG", "en_US.UTF-8")
        .env("WT_SESSION", "1")
        .assert()
        .success()
        .get_output()
        .clone();
    stdout_of(&out)
}

#[test]
fn lists_repositories_with_their_branches() {
    let f = Fixture::new();
    f.add_local_branch("beta", "feat");
    f.checkout("beta", "feat");
    let out = f.jef(&["which"]).assert().success().get_output().clone();
    let stdout = stdout_of(&out);
    let expected = format!(
        "Target directory: {}\nRepositories: all\n\nRepository  Branch\nalpha       main\nbeta        feat\ngamma       main\n",
        f.ws.display()
    );
    assert_eq!(stdout, expected);
}

#[test]
fn status_lists_repositories_in_a_dashboard() {
    let f = Fixture::new();
    f.add_local_branch("beta", "feat");
    f.checkout("beta", "feat");
    let stdout = status(&f, &[]);
    let expected = format!(
        "Workspace : {}\n\
         Projects  : 3\n\
         Clean     : 3\n\
         Modified  : 0\n\
         Untracked : 0\n\n\
         +---------+--------+--------+-------------+\n\
         | PROJECT | BRANCH | STATUS | SYNC        |\n\
         +---------+--------+--------+-------------+\n\
         | alpha   | main   | Clean  | Up to date  |\n\
         | beta    | feat   | Clean  | No upstream |\n\
         | gamma   | main   | Clean  | Up to date  |\n\
         +---------+--------+--------+-------------+\n\n\
         Legend: Clean  Modified  Untracked  Conflict  Ahead  Behind\n",
        f.ws.display()
    );
    assert_eq!(stdout, expected);
    assert!(!stdout.contains("Target directory"));
    assert!(!stdout.contains("Summary:"));
}

#[test]
fn without_the_option_there_is_no_dashboard() {
    let f = Fixture::new();
    f.jef(&["which"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Workspace :").not())
        .stdout(predicate::str::contains("Legend:").not());
}

#[test]
fn short_and_long_status_options_print_the_same() {
    let f = Fixture::new();
    let long = f.jef(&["which", "--status"]).output().unwrap().stdout;
    let short = f.jef(&["which", "-s"]).output().unwrap().stdout;
    assert!(!long.is_empty());
    assert_eq!(long, short);
}

#[test]
fn skipped_and_non_repositories_are_absent() {
    let f = Fixture::new();
    for args in [&["which"][..], &["which", "-s"]] {
        f.jef(args)
            .assert()
            .success()
            .stdout(predicate::str::contains("skipme").not())
            .stdout(predicate::str::contains("plain").not())
            .stdout(predicate::str::contains("loose-file").not());
    }
}

#[test]
fn repo_filter_keeps_order_and_shows_names_as_given() {
    let f = Fixture::new();
    let out = f
        .jef(&["which", "-m", "gamma,alpha"])
        .assert()
        .success()
        .get_output()
        .clone();
    let stdout = stdout_of(&out);
    assert!(stdout.contains("Repositories: gamma,alpha\n"), "{stdout}");
    assert!(
        stdout.ends_with("Repository  Branch\nalpha       main\ngamma       main\n"),
        "{stdout}"
    );
}

#[test]
fn status_repo_filter_keeps_order_and_counts_only_the_selected() {
    let f = Fixture::new();
    let stdout = status(&f, &["-m", "gamma,alpha"]);
    assert_eq!(summary(&stdout, "Projects"), "Projects  : 2");
    let names: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| PROJECT"))
        .map(|l| l[2..].split_whitespace().next().unwrap())
        .collect();
    assert_eq!(names, ["alpha", "gamma"]);
    assert!(!stdout.contains("beta"));
}

#[test]
fn repeated_repo_flags_accumulate() {
    let f = Fixture::new();
    f.jef(&["-m", "alpha", "which", "--repo", "beta"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Repositories: alpha beta"))
        .stdout(predicate::str::contains("beta        main"))
        .stdout(predicate::str::contains("gamma").not());
}

#[test]
fn unknown_repo_exits_2_before_any_output() {
    let f = Fixture::new();
    for name in ["nosuch", "skipme", "plain"] {
        f.jef(&["which", "-m", &format!("alpha,{name}")])
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::contains(format!(
                "unknown repository '{name}' (not a git repository in the target directory, or listed in skip_dirs)"
            )));
    }
}

#[test]
fn directory_flag_overrides_config_and_env() {
    let f = Fixture::new();
    let other = f.root.join("other");
    std::fs::create_dir(&other).unwrap();
    f.jef(&["which", "-d", other.to_str().unwrap()])
        .env("JEF_TARGET_DIR", &f.ws)
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "Target directory: {}",
            other.display()
        )))
        .stdout(predicate::str::contains("alpha").not());
}

#[test]
fn env_target_overrides_config() {
    let f = Fixture::new();
    let other = f.root.join("other");
    std::fs::create_dir(&other).unwrap();
    f.jef(&["which"])
        .env("JEF_TARGET_DIR", &other)
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "Target directory: {}",
            other.display()
        )));
}

#[test]
fn status_shows_the_workspace() {
    let f = Fixture::new();
    let other = f.root.join("other");
    std::fs::create_dir(&other).unwrap();
    f.jef(&["which", "-s", "-d", other.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "Workspace : {}",
            other.display()
        )))
        .stdout(predicate::str::contains("Projects  : 0"));
}

#[test]
fn missing_or_invalid_target_exits_1() {
    let f = Fixture::new();
    f.write_config("");
    f.jef(&["which"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("Target directory is not set."));
    let missing = f.root.join("missing");
    f.jef(&["which", "-d", missing.to_str().unwrap()])
        .assert()
        .code(1)
        .stderr(predicate::str::contains(format!(
            "{} is not a valid directory",
            missing.display()
        )));
}

#[test]
fn invalid_config_exits_1_naming_the_key() {
    let f = Fixture::new();
    f.write_config("target_dri = \"/x\"\n");
    f.jef(&["which"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("target_dri"));
}

#[test]
fn parallel_output_matches_sequential() {
    let f = Fixture::new();
    f.add_local_branch("gamma", "g");
    f.checkout("gamma", "g");
    for extra in [&[][..], &["--status"]] {
        let run = |jobs: &str| {
            let mut args = vec!["which", "-j", jobs];
            args.extend_from_slice(extra);
            f.jef(&args).assert().success().get_output().stdout.clone()
        };
        assert_eq!(run("1"), run("8"), "{extra:?}");
    }
}

#[test]
fn detached_head_is_shown() {
    let f = Fixture::new();
    let sha = f.git_in("alpha", &["rev-parse", "--short", "HEAD"]);
    f.git_in("alpha", &["checkout", "-q", "--detach"]);
    f.jef(&["which", "-m", "alpha"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "alpha       (detached {sha})"
        )));
    let stdout = status(&f, &["-m", "alpha"]);
    assert_eq!(
        cells(&stdout, "alpha"),
        ["alpha", &format!("(detached {sha})"), "Clean", "-"]
    );
}

#[test]
fn piped_output_has_no_escape_codes() {
    let f = Fixture::new();
    for args in [&["which"][..], &["which", "-s"]] {
        f.jef(args)
            .env_remove("NO_COLOR")
            .assert()
            .success()
            .stdout(predicate::str::contains("\x1b").not());
    }
}

#[test]
fn worktree_with_a_git_file_counts_as_a_repository() {
    let f = Fixture::new();
    f.git_in(
        "alpha",
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "wt",
            f.ws.join("alpha-wt").to_str().unwrap(),
        ],
    );
    f.jef(&["which"])
        .assert()
        .success()
        .stdout(predicate::str::contains("alpha-wt    wt"));
    let stdout = status(&f, &[]);
    assert_eq!(
        cells(&stdout, "alpha-wt"),
        ["alpha-wt", "wt", "Clean", "No upstream"]
    );
}

#[test]
fn modified_untracked_and_conflicting_repositories_are_counted_once() {
    let f = Fixture::new();
    // alpha: a modified tracked file and an untracked one: counted once, as Modified
    std::fs::write(f.repo("alpha").join("README.md"), "changed\n").unwrap();
    std::fs::write(f.repo("alpha").join("new.txt"), "new\n").unwrap();
    // beta: only an untracked file
    std::fs::write(f.repo("beta").join("new.txt"), "new\n").unwrap();
    // gamma: a merge that conflicts, left in progress on purpose
    f.git_in("gamma", &["checkout", "-q", "-b", "side"]);
    f.commit_on("gamma", "side", "c.txt");
    f.checkout("gamma", "main");
    f.commit_on("gamma", "main", "c.txt");
    let _ = f
        .git_command(&f.repo("gamma"), &["merge", "-q", "side"])
        .output();
    let stdout = status(&f, &[]);
    assert_eq!(cells(&stdout, "alpha")[2], "Modified");
    assert_eq!(cells(&stdout, "beta")[2], "Untracked");
    assert_eq!(cells(&stdout, "gamma")[2], "Conflict");
    assert_eq!(summary(&stdout, "Projects"), "Projects  : 3");
    assert_eq!(summary(&stdout, "Clean"), "Clean     : 0");
    assert_eq!(summary(&stdout, "Modified"), "Modified  : 2");
    assert_eq!(summary(&stdout, "Untracked"), "Untracked : 1");
}

#[test]
fn sync_shows_ahead_behind_both_and_no_upstream() {
    let f = Fixture::new();
    // alpha: ahead 1
    f.commit_on("alpha", "main", "a.txt");
    // beta: behind 1
    f.remote_commit("beta", "main", "r.txt");
    f.git_in("beta", &["fetch", "-q", "origin"]);
    // gamma: ahead 2 and behind 1 on a pushed branch
    f.git_in("gamma", &["branch", "feat"]);
    f.git_in("gamma", &["push", "-q", "origin", "feat"]);
    f.remote_commit("gamma", "feat", "r.txt");
    f.git_in("gamma", &["fetch", "-q", "origin"]);
    f.checkout("gamma", "feat");
    f.commit_on("gamma", "feat", "g1.txt");
    f.commit_on("gamma", "feat", "g2.txt");
    let stdout = status(&f, &[]);
    assert_eq!(cells(&stdout, "alpha")[3], "Ahead 1");
    assert_eq!(cells(&stdout, "beta")[3], "Behind 1");
    assert_eq!(cells(&stdout, "gamma")[3], "Ahead 2, Behind 1");
}

#[test]
fn it_does_not_fetch() {
    let f = Fixture::new();
    f.remote_commit("alpha", "main", "r.txt");
    let stdout = status(&f, &["-m", "alpha"]);
    assert_eq!(cells(&stdout, "alpha")[3], "Up to date");
}

#[test]
fn status_is_ascii_without_a_utf8_locale() {
    let f = Fixture::new();
    for (term, lang) in [("xterm", "C"), ("dumb", "en_US.UTF-8")] {
        let out = f
            .jef(&["which", "--status"])
            .env("TERM", term)
            .env("LANG", lang)
            .env_remove("WT_SESSION")
            .env_remove("TERM_PROGRAM")
            .env_remove("LC_ALL")
            .env_remove("LC_CTYPE")
            .assert()
            .success()
            .get_output()
            .clone();
        let stdout = stdout_of(&out);
        assert!(stdout.is_ascii(), "{term} {lang}:\n{stdout}");
        assert!(stdout.contains("+---------+"));
    }
}

#[test]
fn unicode_form_on_a_utf8_terminal() {
    let f = Fixture::new();
    f.commit_on("alpha", "main", "a.txt");
    std::fs::write(f.repo("beta").join("new.txt"), "new\n").unwrap();
    let stdout = unicode(&f, &["which", "-s"]);
    assert!(stdout.contains("┌─"), "{stdout}");
    assert!(
        stdout.contains("│ alpha   │ main   │ ✓ Clean     │ ↑ 1        │"),
        "{stdout}"
    );
    assert!(stdout.contains("? Untracked"), "{stdout}");
    assert!(stdout.starts_with("Workspace : "), "{stdout}");
    assert!(!stdout.contains("JEF PROJECT MANAGER"), "{stdout}");
    assert!(stdout
        .ends_with("Legend: ✓ Clean  ! Modified  ? Untracked  ✗ Conflict  ↑ Ahead  ↓ Behind\n"));
}
