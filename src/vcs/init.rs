use std::path::Path;
use awq::AwqState;
use jinshu::{node::TrieNode, storage::{BlockDevice, StorageEngine}};
use noun::Noun;
use std::fs;

use crate::utils::{info, ok};

pub struct FileDevice;

impl BlockDevice for FileDevice {
    // Implement the required methods for the BlockDevice trait
    /// Writes a node to the storage device from the specified physical address.
    fn write_node(&self, lba: u64, data_phys_addr: u64) {
        let bytes = unsafe { std::slice::from_raw_parts(data_phys_addr as *const u8, 4096) };
        fs::create_dir_all(".ji/pages").unwrap();
        fs::write(format!(".ji/pages/{lba}"), bytes).unwrap();
    }
    /// Reads a node from the storage device into the specified physical address.
    fn read_node(&self, lba: u64, dest_phys_addr: u64) {
        let bytes = fs::read(format!(".ji/pages/{lba}")).unwrap();
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest_phys_addr as *mut u8, 4096);
        }
    }
}

pub fn init_repository(p: &Path) {
    if p.join(".ji").exists() {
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
    fs::write(
        p.join(".ji/index"),
        [root.as_ref(), &lba.to_le_bytes()].concat(),
    )
    .expect("failed to write index");
    let state = AwqState::new(&root);
    fs::write(p.join(".ji/HEAD"), state.get_active_root().as_ref()).expect("failed to write HEAD");
    let hex: String = root.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    info("Repository initialized.", &hex);
}
