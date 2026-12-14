//! The TOML configuration file: where it lives, how it is parsed, the effective values
//! (with `-d` and `JEF_TARGET_DIR` applied) and the `jef config` subcommand, including the
//! one-time import of the old `~/.jef/.env`.
//!
//! Location: `JEF_CONFIG` if set; else `$XDG_CONFIG_HOME/jef/config.toml` if XDG_CONFIG_HOME is
//! set; else `~/.config/jef/config.toml` (macOS, Linux) or `%APPDATA%\\jef\\config.toml`
//! (Windows). A missing file is an empty configuration; an unknown key is an error.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::cli::{ConfigArgs, ConfigCommand, GlobalArgs};
use crate::error::{Error, Result};

/// The contents of config.toml.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Directory whose first-level git repositories jef works on (`~` expanded).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_dir: Option<String>,
    /// The default branch (used by sync, merged and delete).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_branch: Option<String>,
    /// Branches `jef merged` never lists or deletes (names or glob patterns).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protected_branches: Vec<String>,
    /// Directory names every command skips (exact names).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skip_dirs: Vec<String>,
    /// `jef migrate` commands, by repository directory name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub migrate: BTreeMap<String, String>,
    /// Git host kinds for `jef compare`, by host name (`github`, `gitlab` or `bitbucket`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub forges: BTreeMap<String, String>,
}

/// The commented template written by `config init` and `config edit` (parses to an empty config).
pub const TEMPLATE: &str = r#"# jef configuration (TOML). Every key is optional.

# Directory whose first-level git repositories jef works on. A leading ~ is expanded.
# -d/--directory and the JEF_TARGET_DIR environment variable override it.
# target_dir = "~/code"

# The default branch: `jef sync` pulls it and brings it into every other branch;
# `jef merged` and `jef delete` use it too.
# default_branch = "main"

# Branches `jef merged` never lists or deletes (names or glob patterns).
# The default branch and origin's HEAD branch are always protected.
# protected_branches = ["dev", "qa", "release/*"]

# Directory names every command skips.
# skip_dirs = ["archived"]

# Commands for `jef migrate`, by repository directory name. Repositories without an entry are
# skipped. Commands get no terminal input (for Docker use "docker exec <container> ..." without -it).
# [migrate]
# order-service = "docker exec order-app php artisan migrate --force"

# The kind of git host for `jef compare` (github, gitlab or bitbucket), by host name.
# github.com, bitbucket.org and hosts with "gitlab" in their name are recognised without it.
# [forges]
# "git.example.com" = "gitlab"
"#;

impl Config {
    /// Parse config.toml text. `origin` names the file in error messages.
    pub fn parse(text: &str, origin: &Path) -> Result<Config> {
        toml::from_str(text).map_err(|e| {
            Error::config(format!(
                "Invalid config file {}: {}",
                origin.display(),
                e.message()
            ))
        })
    }

    /// Load the file at `path`; a missing file is an empty configuration.
    pub fn load(path: &Path) -> Result<Config> {
        match fs::read_to_string(path) {
            Ok(text) => Config::parse(&text, path),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(Error::config(format!(
                "Cannot read config file {}: {e}",
                path.display()
            ))),
        }
    }

    /// The configuration as TOML text.
    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("the configuration always serializes")
    }

    /// The target directory: `-d` (as given), else `JEF_TARGET_DIR`, else `target_dir`
    /// (both with a leading home reference expanded). `None` when none is set.
    pub fn target_dir_setting(&self, directory: Option<&Path>) -> Option<PathBuf> {
        if let Some(dir) = directory {
            return Some(dir.to_path_buf());
        }
        let from_env = env::var("JEF_TARGET_DIR").ok().filter(|v| !v.is_empty());
        from_env
            .or_else(|| self.target_dir.clone().filter(|v| !v.is_empty()))
            .map(|v| PathBuf::from(expand_home(&v)))
    }

    /// The target directory, which must exist (exit 1 otherwise, with the old wording).
    pub fn target_dir(&self, directory: Option<&Path>, config_path: &Path) -> Result<PathBuf> {
        let Some(dir) = self.target_dir_setting(directory) else {
            return Err(Error::config(format!(
                "Target directory is not set. Please provide the absolute path to the target directory \
                 using -d or --directory flag or set target_dir in the config file ({})",
                config_path.display()
            )));
        };
        if !dir.is_dir() {
            return Err(Error::config(format!(
                "{} is not a valid directory",
                dir.display()
            )));
        }
        Ok(dir)
    }

    /// The effective configuration: the file's values with the target directory override applied.
    pub fn effective(&self, directory: Option<&Path>) -> Config {
        let mut effective = self.clone();
        effective.target_dir = self
            .target_dir_setting(directory)
            .map(|p| p.to_string_lossy().into_owned());
        effective
    }
}

/// The user's home directory: `HOME` when set (so tests can isolate it on every platform),
/// else the platform's notion of it.
pub fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
        .or_else(dirs::home_dir)
}

/// Where the configuration file lives (see the module docs).
pub fn config_path() -> PathBuf {
    if let Some(p) = env::var_os("JEF_CONFIG").filter(|p| !p.is_empty()) {
        return PathBuf::from(p);
    }
    if let Some(x) = env::var_os("XDG_CONFIG_HOME").filter(|p| !p.is_empty()) {
        return PathBuf::from(x).join("jef").join("config.toml");
    }
    default_config_dir().join("jef").join("config.toml")
}

#[cfg(windows)]
fn default_config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(not(windows))]
fn default_config_dir() -> PathBuf {
    home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config")
}

/// Replace a leading `~`, `$HOME` or `${HOME}` (alone or followed by `/`) with the home
/// directory. Nothing else is expanded (not `~user`, not other variables).
pub fn expand_home(value: &str) -> String {
    let Some(home) = home_dir() else {
        return value.to_string();
    };
    expand_home_with(value, &home.to_string_lossy())
}

/// [`expand_home`] with an explicit home directory.
pub fn expand_home_with(value: &str, home: &str) -> String {
    if home.is_empty() {
        return value.to_string();
    }
    for prefix in ["${HOME}", "$HOME", "~"] {
        if let Some(rest) = value.strip_prefix(prefix) {
            if rest.is_empty() || rest.starts_with('/') {
                return format!("{home}{rest}");
            }
        }
    }
    value.to_string()
}

// ---------------------------------------------------------------------------------------------
// .env import (ported from lib/load-env.sh, lib/env-list.sh and commands/jef-migrate.sh)

/// Parse .env text as data, exactly like lib/load-env.sh: `KEY=VALUE` lines, blank and `#`
/// lines ignored, whitespace trimmed, one pair of matching surrounding quotes removed, invalid
/// keys ignored, leading home reference expanded with `home`. Later keys override earlier ones.
pub fn parse_env(text: &str, home: &str) -> BTreeMap<String, String> {
    let mut vars = BTreeMap::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw).trim_start();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim_end();
        if !is_valid_key(key) {
            continue;
        }
        let value = strip_quotes(value.trim());
        vars.insert(key.to_string(), expand_home_with(value, home));
    }
    vars
}

fn is_valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn strip_quotes(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2 {
        let (first, last) = (bytes[0], bytes[bytes.len() - 1]);
        if (first == b'"' || first == b'\'') && first == last {
            return &value[1..value.len() - 1];
        }
    }
    value
}

/// Split a comma separated .env list like lib/env-list.sh: entries trimmed, empty ones dropped,
/// an entry with whitespace inside is an error naming `key`.
pub fn parse_env_list(key: &str, raw: &str) -> Result<Vec<String>> {
    let mut items = Vec::new();
    for entry in raw.split(',').map(str::trim).filter(|e| !e.is_empty()) {
        if entry.chars().any(char::is_whitespace) {
            return Err(Error::config(format!(
                "Invalid {key}: '{entry}' contains spaces; separate entries with commas"
            )));
        }
        items.push(entry.to_string());
    }
    Ok(items)
}

/// Split on `;` outside single or double quotes. `None` on an unterminated quote.
pub fn split_outside_quotes(text: &str) -> Option<Vec<String>> {
    let mut entries = Vec::new();
    let mut entry = String::new();
    let mut quote: Option<char> = None;
    for c in text.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '\'' || c == '"' => quote = Some(c),
            None if c == ';' => {
                entries.push(std::mem::take(&mut entry));
                continue;
            }
            None => {}
        }
        entry.push(c);
    }
    entries.push(entry);
    quote.is_none().then_some(entries)
}

/// Parse MIGRATE_CMDS (`name:command; name2:command2`) into the [migrate] table, with the
/// validation of commands/jef-migrate.sh.
pub fn parse_migrate_cmds(raw: &str) -> Result<BTreeMap<String, String>> {
    let entries = split_outside_quotes(raw).ok_or_else(|| {
        Error::config(format!(
            "Invalid MIGRATE_CMDS: unterminated quote in '{raw}'"
        ))
    })?;
    let mut table = BTreeMap::new();
    for entry in entries.iter().map(|e| e.trim()).filter(|e| !e.is_empty()) {
        let invalid = || {
            Error::config(format!(
                "Invalid MIGRATE_CMDS entry '{entry}': expected <repository>:<command>"
            ))
        };
        let (name, command) = entry.split_once(':').ok_or_else(invalid)?;
        let (name, command) = (name.trim(), command.trim());
        if name.is_empty() || command.is_empty() {
            return Err(invalid());
        }
        if table
            .insert(name.to_string(), command.to_string())
            .is_some()
        {
            return Err(Error::config(format!(
                "Invalid MIGRATE_CMDS entry '{entry}': '{name}' is listed more than once"
            )));
        }
    }
    Ok(table)
}

/// Build a [`Config`] from parsed .env variables. Unrelated keys are ignored.
pub fn config_from_env(vars: &BTreeMap<String, String>) -> Result<Config> {
    let get = |k: &str| vars.get(k).map(String::as_str).unwrap_or("");
    let non_empty = |k: &str| Some(get(k).to_string()).filter(|v| !v.is_empty());
    Ok(Config {
        target_dir: non_empty("TARGET_DIR"),
        default_branch: non_empty("DEFAULT_BRANCH"),
        protected_branches: parse_env_list("PROTECTED_BRANCHES", get("PROTECTED_BRANCHES"))?,
        skip_dirs: parse_env_list("SKIP_DIRS", get("SKIP_DIRS"))?,
        migrate: parse_migrate_cmds(get("MIGRATE_CMDS"))?,
        forges: BTreeMap::new(),
    })
}

/// The old installation's .env: `~/.jef/.env`.
pub fn legacy_env_path() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".jef").join(".env"))
}

// ---------------------------------------------------------------------------------------------
// `jef config`

/// Run `jef config <action>`.
pub fn run(global: &GlobalArgs, args: &ConfigArgs) -> Result<()> {
    let path = config_path();
    match &args.action {
        ConfigCommand::Path => println!("{}", path.display()),
        ConfigCommand::Show => show(&path, global)?,
        ConfigCommand::Edit => edit(&path)?,
        ConfigCommand::Init { force } => init(&path, *force)?,
    }
    Ok(())
}

fn show(path: &Path, global: &GlobalArgs) -> Result<()> {
    let config = Config::load(path)?;
    let note = if path.exists() { "" } else { " (not found)" };
    println!("# {}{note}", path.display());
    print!(
        "{}",
        config.effective(global.directory.as_deref()).to_toml()
    );
    Ok(())
}

fn write_file(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
        .map_err(|e| Error::config(format!("Cannot write {}: {e}", path.display())))
}

/// `config init`: import ~/.jef/.env when it exists, else write the template.
fn init(path: &Path, force: bool) -> Result<()> {
    if path.exists() && !force {
        return Err(Error::config(format!(
            "{} already exists. Re-run with --force to overwrite it.",
            path.display()
        )));
    }
    match legacy_env_path().filter(|p| p.is_file()) {
        Some(env_path) => {
            let text = fs::read_to_string(&env_path)?;
            let home = home_dir()
                .map(|h| h.to_string_lossy().into_owned())
                .unwrap_or_default();
            let config = config_from_env(&parse_env(&text, &home))?;
            let body = format!(
                "# Imported from {}\n{}",
                env_path.display(),
                config.to_toml()
            );
            write_file(path, &body)?;
            println!("Imported {} into {}", env_path.display(), path.display());
        }
        None => {
            write_file(path, TEMPLATE)?;
            println!("Wrote {}", path.display());
        }
    }
    Ok(())
}

/// `config edit`: create the file from the template if needed, then open the editor.
fn edit(path: &Path) -> Result<()> {
    if !path.exists() {
        write_file(path, TEMPLATE)?;
    }
    let editor = editor_command();
    let mut words = shell_words::split(&editor)
        .map_err(|e| Error::config(format!("Cannot parse editor command '{editor}': {e}")))?;
    if words.is_empty() {
        return Err(Error::config("The editor command is empty"));
    }
    let program = words.remove(0);
    let status = std::process::Command::new(&program)
        .args(&words)
        .arg(path)
        .status()
        .map_err(|e| Error::config(format!("Cannot start editor '{program}': {e}")))?;
    if !status.success() {
        return Err(Error::config(format!(
            "The editor '{program}' failed ({status})"
        )));
    }
    Config::load(path).map(|_| ())
}

fn editor_command() -> String {
    ["VISUAL", "EDITOR"]
        .iter()
        .filter_map(|k| env::var(k).ok())
        .find(|v| !v.trim().is_empty())
        .unwrap_or_else(|| if cfg!(windows) { "notepad" } else { "vi" }.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = "/home/me";

    fn env(text: &str) -> BTreeMap<String, String> {
        parse_env(text, HOME)
    }

    #[test]
    fn unquoted_value_with_spaces() {
        assert_eq!(
            env("SKIP_DIRS=archived, playground")["SKIP_DIRS"],
            "archived, playground"
        );
    }

    #[test]
    fn one_pair_of_quotes_removed() {
        assert_eq!(env("A=\"x, y\"")["A"], "x, y");
        assert_eq!(env("A='x, y'")["A"], "x, y");
        assert_eq!(env("A=\"'x'\"")["A"], "'x'");
        assert_eq!(env("A=\"x'")["A"], "\"x'");
        assert_eq!(env("A=\"")["A"], "\"");
        assert_eq!(env("A=''")["A"], "");
    }

    #[test]
    fn whitespace_trimmed_and_crlf_tolerated() {
        let vars = env("  KEY  =  value  \r\nOTHER=\t x \r\n");
        assert_eq!(vars["KEY"], "value");
        assert_eq!(vars["OTHER"], "x");
    }

    #[test]
    fn comments_blank_lines_and_invalid_keys_ignored() {
        let vars =
            env("# TARGET_DIR=/x\n\n   # indented\n1A=x\nA-B=x\n=x\nno equals\nA B=x\n_ok=1\nB2=2");
        assert_eq!(vars.keys().collect::<Vec<_>>(), ["B2", "_ok"]);
    }

    #[test]
    fn value_keeps_later_equals_and_last_key_wins() {
        let vars = env("A=b=c\nA=again=1");
        assert_eq!(vars["A"], "again=1");
    }

    #[test]
    fn leading_home_reference_expands() {
        for v in ["~/code", "$HOME/code", "${HOME}/code", "\"~/code\""] {
            assert_eq!(env(&format!("T={v}"))["T"], "/home/me/code", "{v}");
        }
        for v in ["~", "$HOME", "${HOME}"] {
            assert_eq!(env(&format!("T={v}"))["T"], HOME, "{v}");
        }
    }

    #[test]
    fn nothing_else_expands() {
        for v in [
            "~other/code",
            "$HOMEDIR/code",
            "/x/$HOME",
            "$(echo /x)",
            "${HOME}x",
        ] {
            assert_eq!(env(&format!("T={v}"))["T"], v, "{v}");
        }
    }

    #[test]
    fn no_expansion_without_home() {
        assert_eq!(parse_env("T=~/x", "")["T"], "~/x");
    }

    #[test]
    fn env_lists() {
        assert_eq!(parse_env_list("K", " a, ,b ,").unwrap(), ["a", "b"]);
        assert!(parse_env_list("K", "").unwrap().is_empty());
        let err = parse_env_list("SKIP_DIRS", "a b").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Invalid SKIP_DIRS: 'a b' contains spaces; separate entries with commas"
        );
    }

    #[test]
    fn migrate_cmds_split_outside_quotes_and_on_first_colon() {
        let t = parse_migrate_cmds(
            "order:docker exec app sh -c \"a; b\"; user: npm run x:y ;; other:echo 'p;q'",
        )
        .unwrap();
        assert_eq!(t["order"], "docker exec app sh -c \"a; b\"");
        assert_eq!(t["user"], "npm run x:y");
        assert_eq!(t["other"], "echo 'p;q'");
        assert_eq!(t.len(), 3);
    }

    #[test]
    fn migrate_cmds_errors() {
        assert!(parse_migrate_cmds("").unwrap().is_empty());
        let e = parse_migrate_cmds("a:echo \"x").unwrap_err().to_string();
        assert!(e.contains("unterminated quote"), "{e}");
        let e = parse_migrate_cmds("nocolon").unwrap_err().to_string();
        assert!(e.contains("expected <repository>:<command>"), "{e}");
        assert!(parse_migrate_cmds(":cmd").is_err());
        assert!(parse_migrate_cmds("a: ").is_err());
        let e = parse_migrate_cmds("a:x; a:y").unwrap_err().to_string();
        assert!(e.contains("listed more than once"), "{e}");
    }

    #[test]
    fn config_from_a_whole_env_file() {
        let vars = env("TARGET_DIR=~/code\nDEFAULT_BRANCH=main\nPROTECTED_BRANCHES=dev,qa\nSKIP_DIRS=\nMIGRATE_CMDS=\"a:make\"\nOTHER=1");
        let c = config_from_env(&vars).unwrap();
        assert_eq!(c.target_dir.as_deref(), Some("/home/me/code"));
        assert_eq!(c.default_branch.as_deref(), Some("main"));
        assert_eq!(c.protected_branches, ["dev", "qa"]);
        assert!(c.skip_dirs.is_empty());
        assert_eq!(c.migrate["a"], "make");
        // and it round-trips through TOML
        assert_eq!(Config::parse(&c.to_toml(), Path::new("x")).unwrap(), c);
    }

    #[test]
    fn template_is_an_empty_config() {
        assert_eq!(
            Config::parse(TEMPLATE, Path::new("t")).unwrap(),
            Config::default()
        );
    }

    #[test]
    fn toml_parsing() {
        let c = Config::parse(
            "target_dir = \"/x\"\nskip_dirs = [\"a\"]\n[migrate]\n\"order-service\" = \"make\"\n",
            Path::new("c"),
        )
        .unwrap();
        assert_eq!(c.target_dir.as_deref(), Some("/x"));
        assert_eq!(c.skip_dirs, ["a"]);
        assert_eq!(c.migrate["order-service"], "make");
    }

    #[test]
    fn unknown_key_is_named() {
        let e = Config::parse("target_dri = \"/x\"", Path::new("c.toml")).unwrap_err();
        assert_eq!(e.exit_code(), 1);
        assert!(e.to_string().contains("target_dri"), "{e}");
        assert!(e.to_string().contains("c.toml"), "{e}");
    }

    #[test]
    fn missing_file_is_empty() {
        let c = Config::load(Path::new("/definitely/not/here/config.toml")).unwrap();
        assert_eq!(c, Config::default());
    }

    #[test]
    fn home_expansion_helper() {
        assert_eq!(expand_home_with("~/a", "/h"), "/h/a");
        assert_eq!(expand_home_with("~a", "/h"), "~a");
        assert_eq!(expand_home_with("/a", "/h"), "/a");
    }
}
