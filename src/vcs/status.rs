use std::path::Path;

use chrono::{DateTime, Utc};

use crate::utils::info;
use crate::vcs::commit::load_verified;
use crate::vcs::store::{hex, lookup, read_index, read_noun};

pub fn status(root: &Path) {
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

    info("On branch main", "main");
    info("HEAD", &hex(&head));
    info("commits", &index.len().to_string());

    if let Some((commit, signed)) = load_verified(root, &head) {
        info(&commit.title, if signed { "signed" } else { "bad sig" });
        info("files", &commit.files.len().to_string());
        if let Some(when) = DateTime::<Utc>::from_timestamp_millis(commit.timestamp_utc) {
            info(&when.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "utc");
        }
        return;
    }

    if lookup(&index, &head).is_none() {
        info("HEAD not in index", "error");
        return;
    }
    info("no file tracking yet", "soon");
}
