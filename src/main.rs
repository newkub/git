//! `cli-git` — dual-mode entry point.
//!
//! - `cli-git` (no args) or `cli-git tui [path]` → interactive ratatui TUI.
//! - `cli-git <subcommand>` → non-interactive text/`--json` output.
//!
//! Global flags: `--data-dir <path>` (or `CLI_GIT_HOME` env, default
//! `~/cli-git`), `--dir <path>`.

mod cli;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match cli::dispatch(&args) {
        Ok(cli::Outcome::Interactive { cwd, data_dir }) => {
            match cli_git::presentation::tui::run::run(cwd, data_dir) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Ok(cli::Outcome::Done(code)) => ExitCode::from(code as u8),
        Err(e) => {
            eprintln!("error: {e}");
            cli::print_help();
            ExitCode::from(2)
        }
    }
}
