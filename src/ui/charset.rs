//! Whether the terminal can show Unicode (box-drawing borders and symbols) or only ASCII.
//!
//! Decided once at startup from the environment, like colour, and never from whether output
//! is redirected. Unix: the first non-empty of `LC_ALL`, `LC_CTYPE` and `LANG` must name UTF-8
//! and `TERM` must not be `dumb` or `linux`. Windows: only Windows Terminal (`WT_SESSION`) or
//! a terminal that sets `TERM_PROGRAM`.

use std::sync::atomic::{AtomicBool, Ordering};

static UNICODE: AtomicBool = AtomicBool::new(false);

/// The characters a table and its symbols are drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charset {
    Unicode,
    Ascii,
}

/// The environment values the decision depends on.
#[derive(Debug, Clone, Default)]
pub struct Env {
    pub lc_all: Option<String>,
    pub lc_ctype: Option<String>,
    pub lang: Option<String>,
    pub term: Option<String>,
    pub wt_session: Option<String>,
    pub term_program: Option<String>,
    pub windows: bool,
}

impl Env {
    /// The values of this process.
    pub fn from_process() -> Self {
        let var = |name: &str| std::env::var(name).ok();
        Env {
            lc_all: var("LC_ALL"),
            lc_ctype: var("LC_CTYPE"),
            lang: var("LANG"),
            term: var("TERM"),
            wt_session: var("WT_SESSION"),
            term_program: var("TERM_PROGRAM"),
            windows: cfg!(windows),
        }
    }
}

/// The charset for this environment.
pub fn decide(env: &Env) -> Charset {
    let set = |value: &Option<String>| value.as_deref().is_some_and(|v| !v.is_empty());
    let unicode = if env.windows {
        set(&env.wt_session) || set(&env.term_program)
    } else {
        let locale = [&env.lc_all, &env.lc_ctype, &env.lang]
            .into_iter()
            .find(|value| set(value))
            .and_then(|value| value.as_deref())
            .unwrap_or("")
            .to_ascii_lowercase();
        let utf8 = locale.contains("utf-8") || locale.contains("utf8");
        let basic_terminal = matches!(env.term.as_deref(), Some("dumb" | "linux"));
        utf8 && !basic_terminal
    };
    if unicode {
        Charset::Unicode
    } else {
        Charset::Ascii
    }
}

/// Decide once, at startup.
pub fn init() {
    set(decide(&Env::from_process()));
}

/// Choose the charset explicitly.
pub fn set(charset: Charset) {
    UNICODE.store(charset == Charset::Unicode, Ordering::Relaxed);
}

/// The charset in use.
pub fn current() -> Charset {
    if UNICODE.load(Ordering::Relaxed) {
        Charset::Unicode
    } else {
        Charset::Ascii
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unix(lc_all: Option<&str>, lc_ctype: Option<&str>, lang: Option<&str>, term: &str) -> Env {
        let owned = |v: Option<&str>| v.map(String::from);
        Env {
            lc_all: owned(lc_all),
            lc_ctype: owned(lc_ctype),
            lang: owned(lang),
            term: Some(term.to_string()),
            ..Env::default()
        }
    }

    #[test]
    fn utf8_locale_is_unicode() {
        let env = unix(None, None, Some("en_US.UTF-8"), "xterm-256color");
        assert_eq!(decide(&env), Charset::Unicode);
        let env = unix(None, None, Some("en_US.utf8"), "xterm");
        assert_eq!(decide(&env), Charset::Unicode);
    }

    #[test]
    fn other_locales_are_ascii() {
        assert_eq!(decide(&unix(None, None, None, "xterm")), Charset::Ascii);
        assert_eq!(
            decide(&unix(None, None, Some("C"), "xterm")),
            Charset::Ascii
        );
        assert_eq!(
            decide(&unix(None, None, Some("en_US.ISO-8859-1"), "xterm")),
            Charset::Ascii
        );
    }

    #[test]
    fn first_non_empty_locale_variable_wins() {
        let env = unix(Some("C"), None, Some("en_US.UTF-8"), "xterm");
        assert_eq!(decide(&env), Charset::Ascii);
        let env = unix(Some(""), Some("en_US.UTF-8"), Some("C"), "xterm");
        assert_eq!(decide(&env), Charset::Unicode);
    }

    #[test]
    fn dumb_and_linux_terminals_are_ascii() {
        for term in ["dumb", "linux"] {
            let env = unix(None, None, Some("en_US.UTF-8"), term);
            assert_eq!(decide(&env), Charset::Ascii, "{term}");
        }
    }

    #[test]
    fn windows_needs_a_modern_terminal() {
        let windows = Env {
            windows: true,
            lang: Some("en_US.UTF-8".into()),
            ..Env::default()
        };
        assert_eq!(decide(&windows), Charset::Ascii);
        let terminal = Env {
            wt_session: Some("1".into()),
            ..windows.clone()
        };
        assert_eq!(decide(&terminal), Charset::Unicode);
        let program = Env {
            term_program: Some("vscode".into()),
            ..windows
        };
        assert_eq!(decide(&program), Charset::Unicode);
    }
}
