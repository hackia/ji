use awq::AwqState;
use clap::Command;
use crossterm::{style::Stylize, terminal::size};
use jinshu::{
    node::TrieNode,
    storage::{BlockDevice, StorageEngine},
};
use noun::Noun;
use std::fs;
use std::path::Path;

struct FileDevice;

impl BlockDevice for FileDevice {
    fn write_node(&self, lba: u64, data_phys_addr: u64) {
        let bytes = unsafe { std::slice::from_raw_parts(data_phys_addr as *const u8, 4096) };
        fs::create_dir_all(".ji/pages").unwrap();
        fs::write(format!(".ji/pages/{lba}"), bytes).unwrap();
    }

    fn read_node(&self, lba: u64, dest_phys_addr: u64) {
        let bytes = fs::read(format!(".ji/pages/{lba}")).unwrap();
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest_phys_addr as *mut u8, 4096);
        }
    }
}
fn cli() -> Command {
    Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .subcommand_required(true)
        .subcommand(Command::new("init").about("Initialize the repository"))
        .subcommand(Command::new("mount").about("Mount a commit"))
}
fn badge(x: &str) -> String {
    let short: String = x.chars().take(7).collect();
    format!("{short:^7}")
}

fn ok(message: &str) {
    info(message, "ok");
}

fn info(message: &str, x: &str) {
    let width = size().expect("failed to get window size").0 as usize;
    let label = badge(x);
    let padding = width
        .saturating_sub(message.chars().count())
        .saturating_sub(8)
        .saturating_sub(6);
    println!(
        "{} {}{}{}{}{}",
        "*".green().bold(),
        message.white(),
        " ".repeat(padding),
        "[ ".cyan().bold(),
        label.green().bold(),
        " ]".cyan().bold()
    );
}
fn main() {
    let matches = cli().get_matches();

    match matches.subcommand() {
        Some(("init", _)) => {
            if Path::new(".ji").exists() {
                ok("Repository already initialized");
                return;
            }
            let device = FileDevice;
            let node = TrieNode::new();
            let root = Noun::of(&node.calculate_noun());
            let mut engine = StorageEngine::new(1024, &device);
            let lba = engine
                .persist_node(&node as *const TrieNode as u64)
                .expect("disk full");
            fs::write(".ji/index", [root.as_ref(), &lba.to_le_bytes()].concat())
                .expect("failed to write index");
            let state = AwqState::new(&root);
            fs::write(".ji/HEAD", state.get_active_root().as_ref()).expect("failed to write HEAD");
            let hex: String = root.as_ref().iter().map(|b| format!("{b:02x}")).collect();
            info("Repository initialized.", &hex);
        }
        Some(("mount", _)) => {
            ok("Mounting a commit.");
        }
        _ => unreachable!(),
    }
}
