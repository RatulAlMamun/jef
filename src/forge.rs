//! Git hosts ("forges"): turning an origin URL into the host's web address and building the
//! page that compares two branches. Pure functions, no I/O.

use std::collections::BTreeMap;
use std::fmt;

/// The kinds of git host jef knows the compare page of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    GitHub,
    GitLab,
    Bitbucket,
}

impl Kind {
    /// The kind named in the `[forges]` table (`github`, `gitlab` or `bitbucket`).
    pub fn parse(name: &str) -> Option<Kind> {
        match name.trim().to_ascii_lowercase().as_str() {
            "github" => Some(Kind::GitHub),
            "gitlab" => Some(Kind::GitLab),
            "bitbucket" => Some(Kind::Bitbucket),
            _ => None,
        }
    }

    /// The kind guessed from the host name alone.
    pub fn guess(host: &str) -> Option<Kind> {
        let host = host.to_ascii_lowercase();
        if host == "github.com" || host == "www.github.com" {
            Some(Kind::GitHub)
        } else if host.contains("gitlab") {
            Some(Kind::GitLab)
        } else if host == "bitbucket.org" || host == "www.bitbucket.org" {
            Some(Kind::Bitbucket)
        } else {
            None
        }
    }
}

/// The web address of a repository: `scheme://host/path`, without `.git`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Web {
    pub scheme: &'static str,
    pub host: String,
    pub path: String,
}

impl fmt::Display for Web {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}://{}/{}", self.scheme, self.host, self.path)
    }
}

/// Why a repository has no compare page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForgeError {
    /// The origin is a local path, `file://` URL or something else without a web host.
    NotWeb(String),
    /// The host is not in `[forges]` and its name does not say what it is.
    UnknownHost(String),
    /// `[forges]` names the host with a kind jef doesn't know.
    BadKind { host: String, kind: String },
}

impl fmt::Display for ForgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ForgeError::NotWeb(url) => write!(f, "origin ({url}) is not on a web host"),
            ForgeError::UnknownHost(host) => write!(
                f,
                "unknown git host {host}; name it in the config file, e.g. \
                 forges = {{ \"{host}\" = \"gitlab\" }} (github, gitlab or bitbucket)"
            ),
            ForgeError::BadKind { host, kind } => write!(
                f,
                "[forges] gives {host} the kind \"{kind}\"; use github, gitlab or bitbucket"
            ),
        }
    }
}

/// The web address behind an origin URL: scp-style `user@host:path`, `ssh://`, `git://`,
/// `https://` or `http://`. Credentials, a port and a trailing `.git` are dropped; `http`
/// stays `http`, everything else becomes `https`.
pub fn web(remote: &str) -> Result<Web, ForgeError> {
    let not_web = || ForgeError::NotWeb(remote.to_string());
    let remote = remote.trim();
    let (scheme, rest) = if let Some((scheme, rest)) = remote.split_once("://") {
        let scheme = match scheme.to_ascii_lowercase().as_str() {
            "http" => "http",
            "https" | "ssh" | "git" | "git+ssh" | "ssh+git" => "https",
            _ => return Err(not_web()),
        };
        let (authority, path) = rest.split_once('/').ok_or_else(not_web)?;
        (scheme, (authority.to_string(), path.to_string()))
    } else {
        // scp-style: [user@]host:path, where host has no '/' (else it is a local path)
        let (authority, path) = remote.split_once(':').ok_or_else(not_web)?;
        if authority.is_empty() || authority.contains('/') || authority.contains('\\') {
            return Err(not_web());
        }
        // a Windows drive letter such as C:\repo or C:/repo
        if authority.len() == 1 && (path.starts_with('\\') || path.starts_with('/')) {
            return Err(not_web());
        }
        ("https", (authority.to_string(), path.to_string()))
    };
    let (authority, path) = rest;
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let host = host_port
        .strip_prefix('[')
        .and_then(|h| h.split_once(']').map(|(h, _)| h))
        .unwrap_or_else(|| host_port.split(':').next().unwrap_or(""));
    if host.is_empty() {
        return Err(not_web());
    }
    let path = path.trim_matches('/');
    let path = path
        .strip_suffix(".git")
        .unwrap_or(path)
        .trim_end_matches('/');
    if path.is_empty() {
        return Err(not_web());
    }
    Ok(Web {
        scheme,
        host: host.to_ascii_lowercase(),
        path: path.to_string(),
    })
}

/// The host's kind: the `[forges]` entry for it (host names compared without case), else the guess.
pub fn kind(host: &str, forges: &BTreeMap<String, String>) -> Result<Kind, ForgeError> {
    if let Some((_, name)) = forges.iter().find(|(h, _)| h.eq_ignore_ascii_case(host)) {
        return Kind::parse(name).ok_or_else(|| ForgeError::BadKind {
            host: host.to_string(),
            kind: name.clone(),
        });
    }
    Kind::guess(host).ok_or_else(|| ForgeError::UnknownHost(host.to_string()))
}

/// The page that shows the changes in `branch` compared against `base`.
pub fn compare_url(web: &Web, kind: Kind, branch: &str, base: &str) -> String {
    let (branch, base) = (encode(branch), encode(base));
    match kind {
        Kind::GitHub => format!("{web}/compare/{base}...{branch}"),
        Kind::GitLab => format!("{web}/-/compare/{base}...{branch}"),
        Kind::Bitbucket => format!("{web}/branches/compare/{branch}%0D{base}"),
    }
}

/// Percent-encode a branch name for a URL path, keeping unreserved characters and `/`.
pub fn encode(name: &str) -> String {
    let mut text = String::with_capacity(name.len());
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            text.push(byte as char);
        } else {
            text.push_str(&format!("%{byte:02X}"));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base(url: &str) -> String {
        web(url).unwrap().to_string()
    }

    #[test]
    fn remote_forms() {
        assert_eq!(
            base("git@github.com:acme/api.git"),
            "https://github.com/acme/api"
        );
        assert_eq!(
            base("ssh://git@github.com:22/acme/api.git"),
            "https://github.com/acme/api"
        );
        assert_eq!(
            base("https://user:token@gitlab.example.com/group/sub/api.git"),
            "https://gitlab.example.com/group/sub/api"
        );
        assert_eq!(
            base("http://git.example.com/team/api"),
            "http://git.example.com/team/api"
        );
        assert_eq!(
            base("https://github.com/acme/api.git/"),
            "https://github.com/acme/api"
        );
        assert_eq!(
            base("git://GitHub.com/acme/api.git"),
            "https://github.com/acme/api"
        );
    }

    #[test]
    fn local_paths_are_not_web() {
        for url in [
            "/srv/git/api.git",
            "../api.git",
            "file:///srv/git/api.git",
            "C:\\repos\\api.git",
            "C:/repos/api.git",
            "",
        ] {
            assert!(
                matches!(web(url), Err(ForgeError::NotWeb(_))),
                "{url} should not be web"
            );
        }
    }

    #[test]
    fn urls_per_kind() {
        let w = web("git@github.com:acme/api.git").unwrap();
        assert_eq!(
            compare_url(&w, Kind::GitHub, "feature", "main"),
            "https://github.com/acme/api/compare/main...feature"
        );
        assert_eq!(
            compare_url(&w, Kind::GitLab, "feature", "main"),
            "https://github.com/acme/api/-/compare/main...feature"
        );
        assert_eq!(
            compare_url(&w, Kind::Bitbucket, "feature", "main"),
            "https://github.com/acme/api/branches/compare/feature%0Dmain"
        );
    }

    #[test]
    fn branch_names_are_encoded() {
        assert_eq!(encode("feature/login"), "feature/login");
        assert_eq!(encode("fix#1"), "fix%231");
        assert_eq!(encode("a+b%c"), "a%2Bb%25c");
        assert_eq!(encode("ünï"), "%C3%BCn%C3%AF");
    }

    #[test]
    fn kinds() {
        let mut forges = BTreeMap::new();
        assert_eq!(kind("github.com", &forges), Ok(Kind::GitHub));
        assert_eq!(kind("gitlab.example.com", &forges), Ok(Kind::GitLab));
        assert_eq!(kind("bitbucket.org", &forges), Ok(Kind::Bitbucket));
        assert_eq!(
            kind("git.example.com", &forges),
            Err(ForgeError::UnknownHost("git.example.com".into()))
        );
        forges.insert("Git.Example.com".to_string(), "GitLab".to_string());
        forges.insert("github.com".to_string(), "bitbucket".to_string());
        forges.insert("odd.example.com".to_string(), "gitea".to_string());
        assert_eq!(kind("git.example.com", &forges), Ok(Kind::GitLab));
        assert_eq!(kind("github.com", &forges), Ok(Kind::Bitbucket));
        assert!(matches!(
            kind("odd.example.com", &forges),
            Err(ForgeError::BadKind { .. })
        ));
    }

    #[test]
    fn unknown_host_message_names_forges() {
        let text = ForgeError::UnknownHost("git.example.com".into()).to_string();
        assert!(text.contains("git.example.com") && text.contains("forges"));
    }
}
