use std::path::Path;

use jinshu::node::TrieNode;

use crate::utils::{info, justified};
use crate::vcs::commit::load_verified;
use crate::vcs::store::{hex, load_page, lookup, read_index, read_noun};

fn message(node: &TrieNode) -> String {
    let n = node.param as usize;
    if n == 0 || n > node.payload.len() {
        return "empty".into();
    }
    String::from_utf8_lossy(&node.payload[..n]).into_owned()
}

pub fn log(root: &Path) {
    let ji = root.join(".ji");
    if !ji.exists() {
        info("Not a repository", "error");
        return;
    }
    let Some(head) = read_noun(&ji.join("HEAD")) else {
        info("HEAD unreadable", "error");
        return;
    };
    let Some(index) = read_index(&ji.join("index")) else {
        info("index unreadable", "error");
        return;
    };

    if log_commits(root, &head) {
        return;
    }

    let mut current = head;
    let mut seen = Vec::new();
    loop {
        if seen.contains(&current) {
            info("cycle in history", "error");
            break;
        }
        seen.push(current.clone());

        let Some(lba) = lookup(&index, &current) else {
            info("commit missing from index", "miss");
            break;
        };
        let Some(node) = load_page(lba) else {
            info("page missing", "miss");
            break;
        };

        info(&message(&node), &hex(&current));

        let Some(parent) = node.get_branch(0) else {
            break;
        };
        current = parent.clone();
    }
}

fn log_commits(root: &Path, head: &noun::Noun) -> bool {
    if load_verified(root, head).is_none() {
        return false;
    }
    let mut current = head.clone();
    let mut seen = Vec::new();
    loop {
        if seen.contains(&current) {
            info("cycle in history", "error");
            break;
        }
        seen.push(current.clone());
        let Some((commit, signed)) = load_verified(root, &current) else {
            info("commit missing", "miss");
            break;
        };
        let badge = if signed { hex(&current) } else { "bad sig".into() };
        info(&commit.title, &badge);
        justified(&commit.why);
        let Some(parent) = commit.parent else {
            break;
        };
        current = parent;
    }
    true
}
