use std::path::Path;

use jinshu::node::TrieNode;

use crate::utils::{info, justified};
use crate::vcs::commit::{Commit, load_verified};
use crate::vcs::store::{hex, load_page, lookup, read_index, read_noun};

fn message(node: &TrieNode) -> String {
    let n = node.param as usize;
    if n == 0 || n > node.payload.len() {
        return "empty".into();
    }
    String::from_utf8_lossy(&node.payload[..n]).into_owned()
}

pub fn log(root: &Path, role: Option<&str>) {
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

    if log_commits(root, &head, role) {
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

fn description<'a>(commit: &'a Commit, role: Option<&str>) -> &'a str {
    role.and_then(|role| commit.role_descriptions.get(role))
        .map_or(&commit.why, String::as_str)
}

fn log_commits(root: &Path, head: &noun::Noun, role: Option<&str>) -> bool {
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
        let badge = if signed {
            hex(&current)
        } else {
            "bad sig".into()
        };
        info(&commit.title, &badge);
        justified(description(&commit, role));
        let Some(parent) = commit.parent else {
            break;
        };
        current = parent;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn role_description_falls_back_to_general_description() {
        let mut commit = Commit {
            parent: None,
            tree: noun::Noun::of(b"tree"),
            title: "Connexion".into(),
            why: "Description générale".into(),
            what: None,
            how: None,
            context: None,
            role_descriptions: BTreeMap::new(),
            author: "ada".into(),
            author_key: [0; 32],
            timestamp_utc: 0,
            files: vec![],
        };
        commit
            .role_descriptions
            .insert("designer".into(), "Nouveau formulaire".into());
        assert_eq!(description(&commit, None), "Description générale");
        assert_eq!(description(&commit, Some("designer")), "Nouveau formulaire");
        assert_eq!(
            description(&commit, Some("testeur")),
            "Description générale"
        );
    }
}
