use clap::Command;

use crate::{utils::ok, vcs::init::init_repository};

pub mod utils;

pub mod vcs;
fn cli() -> Command {
    Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .subcommand_required(true)
        .subcommand(Command::new("init").about("Initialize the repository"))
        .subcommand(Command::new("mount").about("Mount a commit"))
        .subcommand(Command::new("status").about("Show repository status"))
        .subcommand(Command::new("log").about("Show commit history"))
        .subcommand(Command::new("commit").about("Record a signed commit"))
}

fn main() {
    let matches = cli().get_matches();

    match matches.subcommand() {
        Some(("init", _)) => {
            init_repository(std::path::Path::new("."));
        }
        Some(("mount", _)) => {
            ok("Mounting a commit.");
        }
        Some(("status", _)) => {
            crate::vcs::status::status(std::path::Path::new("."));
        }
        Some(("log", _)) => {
            crate::vcs::log::log(std::path::Path::new("."));
        }
        Some(("commit", _)) => {
            crate::vcs::commit::commit_repository(std::path::Path::new("."));
        }
        _ => unreachable!(),
    }
}
