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
        _ => unreachable!(),
    }
}
