use std::fs;
use std::path::Path;

use jinshu::node::TrieNode;
use jinshu::storage::BlockDevice;
use noun::Noun;

use crate::vcs::init::FileDevice;

pub fn read_noun(path: &Path) -> Option<Noun> {
    let bytes = fs::read(path).ok()?;
    Noun::from_bytes(&bytes)
}

pub fn read_index(path: &Path) -> Option<Vec<(Noun, u64)>> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() % 40 != 0 {
        return None;
    }
    let mut entries = Vec::new();
    for chunk in bytes.chunks(40) {
        let noun = Noun::from_bytes(&chunk[..32])?;
        let lba = u64::from_le_bytes(chunk[32..40].try_into().ok()?);
        entries.push((noun, lba));
    }
    Some(entries)
}

pub fn lookup(index: &[(Noun, u64)], noun: &Noun) -> Option<u64> {
    index.iter().find(|(n, _)| n == noun).map(|(_, lba)| *lba)
}

pub fn load_page(lba: u64) -> Option<TrieNode> {
    let path = format!(".ji/pages/{lba}");
    if !Path::new(&path).exists() {
        return None;
    }
    let mut node = TrieNode::new();
    FileDevice.read_node(lba, &mut node as *mut TrieNode as u64);
    Some(node)
}

pub fn hex(noun: &Noun) -> String {
    noun.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}
