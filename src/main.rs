//! The `jef` binary: parse the command line, run the command, map errors to exit codes.

use std::process::ExitCode;

use jef::cli::Cli;

fn main() -> ExitCode {
    quiet_on_broken_pipe();
    // clap prints help/version (exit 0) and usage errors (exit 2) itself.
    let cli = Cli::parse_args();
    jef::ui::color::init(cli.global.no_color);
    jef::ui::charset::init();
    if cli.global.no_progress {
        jef::ui::progress::disable();
    }
    match jef::commands::dispatch(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            e.report();
            ExitCode::from(e.exit_code())
        }
    }
}

/// `jef status | head`: when the reader closes the pipe, printing fails and `println!` panics.
/// Exit quietly with 141 (128 + SIGPIPE, what a shell reports) instead of showing the panic.
fn quiet_on_broken_pipe() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("");
        if message.contains("Broken pipe") || message.contains("os error 32") {
            std::process::exit(141);
        }
        default_hook(info);
    }));
}
