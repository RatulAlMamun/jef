//! What `jef status` and `jef which` both read from a repository: changes in the working tree,
//! the position against `origin/<branch>` and the operation in progress, as typed values.
//! Each command decides how to show them.

use crate::git::Git;

/// Conflicted, changed and untracked entries of `git status --porcelain`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Changes {
    pub conflicted: usize,
    pub changed: usize,
    pub untracked: usize,
}

impl Changes {
    /// Read the changes of the repository.
    pub fn read(git: &Git) -> Self {
        let porcelain = git.stdout(["status", "--porcelain"]).unwrap_or_default();
        Self::from_porcelain(&porcelain)
    }

    /// Count the entries of `git status --porcelain` output.
    pub fn from_porcelain(porcelain: &str) -> Self {
        let mut changes = Changes::default();
        for line in porcelain.lines().filter(|line| !line.is_empty()) {
            match line.get(..2).unwrap_or("") {
                "DD" | "AU" | "UD" | "UA" | "DU" | "AA" | "UU" => changes.conflicted += 1,
                "??" => changes.untracked += 1,
                _ => changes.changed += 1,
            }
        }
        changes
    }
}

/// The current branch against its remote-tracking ref `origin/<branch>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginSync {
    UpToDate,
    Ahead(usize),
    Behind(usize),
    Diverged {
        ahead: usize,
        behind: usize,
    },
    /// `origin/<branch>` does not exist locally.
    NoUpstream,
    /// A detached HEAD, or a comparison git could not make.
    Unknown,
}

impl OriginSync {
    /// Compare `branch` with `origin/<branch>` using the local remote-tracking refs.
    pub fn read(git: &Git, branch: &str) -> Self {
        if !git.remote_branch_exists(branch) {
            return OriginSync::NoUpstream;
        }
        let local = format!("refs/heads/{branch}");
        let remote = format!("refs/remotes/origin/{branch}");
        match git.ahead_behind(&local, &remote) {
            Some((ahead, behind)) => Self::from_counts(ahead, behind),
            None => OriginSync::Unknown,
        }
    }

    /// The position for these counts of commits only here and only on origin.
    pub fn from_counts(ahead: usize, behind: usize) -> Self {
        match (ahead, behind) {
            (0, 0) => OriginSync::UpToDate,
            (ahead, 0) => OriginSync::Ahead(ahead),
            (0, behind) => OriginSync::Behind(behind),
            (ahead, behind) => OriginSync::Diverged { ahead, behind },
        }
    }
}

/// A merge, rebase, cherry-pick or revert that is not finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    None,
    Merging,
    Rebasing,
    CherryPicking,
    Reverting,
}

impl Operation {
    /// The operation in progress in the repository.
    pub fn read(git: &Git) -> Self {
        if git.merge_in_progress() {
            Operation::Merging
        } else if git.rebase_in_progress() {
            Operation::Rebasing
        } else if git.ok(["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"]) {
            Operation::CherryPicking
        } else if git.ok(["rev-parse", "-q", "--verify", "REVERT_HEAD"]) {
            Operation::Reverting
        } else {
            Operation::None
        }
    }

    /// The word `jef status` shows; empty when there is none.
    pub fn label(self) -> &'static str {
        match self {
            Operation::None => "",
            Operation::Merging => "merging",
            Operation::Rebasing => "rebasing",
            Operation::CherryPicking => "cherry-picking",
            Operation::Reverting => "reverting",
        }
    }
}

/// The one class a repository falls into on the `jef which` dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusClass {
    Clean,
    Untracked,
    Modified,
    Conflict,
}

impl StatusClass {
    /// The first class that applies: conflicts or an operation in progress, then tracked
    /// changes, then untracked files only, else clean.
    pub fn classify(changes: &Changes, operation: Operation) -> Self {
        if changes.conflicted > 0 || operation != Operation::None {
            StatusClass::Conflict
        } else if changes.changed > 0 {
            StatusClass::Modified
        } else if changes.untracked > 0 {
            StatusClass::Untracked
        } else {
            StatusClass::Clean
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_counts() {
        let porcelain = " M a.txt\nM  b.txt\n?? c.txt\n?? d.txt\nUU e.txt\nAA f.txt\n";
        assert_eq!(
            Changes::from_porcelain(porcelain),
            Changes {
                conflicted: 2,
                changed: 2,
                untracked: 2
            }
        );
        assert_eq!(Changes::from_porcelain(""), Changes::default());
    }

    #[test]
    fn origin_positions() {
        assert_eq!(OriginSync::from_counts(0, 0), OriginSync::UpToDate);
        assert_eq!(OriginSync::from_counts(2, 0), OriginSync::Ahead(2));
        assert_eq!(OriginSync::from_counts(0, 3), OriginSync::Behind(3));
        assert_eq!(
            OriginSync::from_counts(2, 3),
            OriginSync::Diverged {
                ahead: 2,
                behind: 3
            }
        );
    }

    #[test]
    fn status_class_precedence() {
        let none = Operation::None;
        let all = Changes {
            conflicted: 1,
            changed: 1,
            untracked: 1,
        };
        let changed_and_untracked = Changes {
            conflicted: 0,
            changed: 2,
            untracked: 1,
        };
        let untracked = Changes {
            untracked: 1,
            ..Changes::default()
        };
        assert_eq!(StatusClass::classify(&all, none), StatusClass::Conflict);
        assert_eq!(
            StatusClass::classify(&changed_and_untracked, none),
            StatusClass::Modified
        );
        assert_eq!(
            StatusClass::classify(&untracked, none),
            StatusClass::Untracked
        );
        assert_eq!(
            StatusClass::classify(&Changes::default(), none),
            StatusClass::Clean
        );
        assert_eq!(
            StatusClass::classify(&Changes::default(), Operation::Rebasing),
            StatusClass::Conflict
        );
    }

    #[test]
    fn operation_labels() {
        assert_eq!(Operation::None.label(), "");
        assert_eq!(Operation::CherryPicking.label(), "cherry-picking");
    }
}
