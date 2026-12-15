//! `multi` command-line interface.

mod api;
mod cli;

use std::process::ExitCode;

use clap::Parser;
use multi_core::error::Error;

fn main() -> ExitCode {
    let args = cli::Cli::parse();
    multi_core::logging::init(args.verbose);

    match cli::run(&args) {
        Ok(()) => {}
        Err(Error::Usage(message)) => {
            eprintln!("Error: {message}");
            return ExitCode::from(2);
        }
        Err(err) => {
            log::error!("{err}");
            return ExitCode::from(1);
        }
    }

    // After commands that clone or switch branches, warn when sub-repos are
    // not on their expected branch. The command itself succeeded, so this
    // stays a warning.
    if args.command.runs_post_branch_check() {
        if let Err(err) = cli::post_command_branch_check(args.install_set()) {
            log::warn!("{err}");
        }
    }
    ExitCode::SUCCESS
}
