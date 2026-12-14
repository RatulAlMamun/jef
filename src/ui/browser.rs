//! Opening a URL in the browser: the program named by `JEF_BROWSER` when it is set, else the
//! system's default (`open` on macOS, `rundll32 url.dll,FileProtocolHandler` on Windows,
//! `xdg-open` elsewhere). The URL is one argument; no shell is involved.

use std::env;
use std::process::{Command, Stdio};

/// Open `url`. Errors name the launcher and what went wrong.
pub fn open(url: &str) -> Result<(), String> {
    let mut cmd = launcher();
    let program = cmd.get_program().to_string_lossy().into_owned();
    cmd.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    match cmd.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{program} exited with {status}")),
        Err(e) => Err(format!("could not start {program}: {e}")),
    }
}

fn launcher() -> Command {
    if let Some(program) = env::var_os("JEF_BROWSER").filter(|v| !v.is_empty()) {
        return Command::new(program);
    }
    if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut cmd = Command::new("rundll32");
        cmd.arg("url.dll,FileProtocolHandler");
        cmd
    } else {
        Command::new("xdg-open")
    }
}
