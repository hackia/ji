use clap::{Arg, ArgAction, Command};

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
        .subcommand(
            Command::new("log").about("Show commit history").arg(
                Arg::new("role")
                    .long("role")
                    .value_name("ROLE")
                    .help("Show the description for this role when available"),
            ),
        )
        .subcommand(
            Command::new("commit").about("Record a signed commit").arg(
                Arg::new("role-description")
                    .long("role-description")
                    .value_name("ROLE=DESCRIPTION")
                    .action(ArgAction::Append)
                    .value_parser(crate::vcs::commit::parse_role_description)
                    .help("Add an optional description for a role; may be repeated"),
            ),
        )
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
        Some(("log", args)) => {
            crate::vcs::log::log(
                std::path::Path::new("."),
                args.get_one::<String>("role").map(String::as_str),
            );
        }
        Some(("commit", args)) => {
            let descriptions = args
                .get_many::<(String, String)>("role-description")
                .into_iter()
                .flatten()
                .cloned()
                .collect();
            if let Err(err) =
                crate::vcs::commit::commit_repository(std::path::Path::new("."), descriptions)
            {
                eprintln!("error: {err}");
                std::process::exit(1);
            }
        }
        _ => unreachable!(),
    }
}
