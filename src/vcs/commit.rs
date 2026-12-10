use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use inquire::validator::{ErrorMessage, Validation};
use inquire::{Confirm, Editor, Text};
use noun::Noun;
use rand_core::OsRng;

use crate::utils::{info, justified};
use crate::vcs::store::{self, hex, read_noun};

const COMMIT_MAGIC: &[u8] = b"jic1";
const COMMIT_ROLE_MAGIC: &[u8] = b"jic2";
const TREE_MAGIC: &[u8] = b"jit1";
const FILE_KIND: u8 = 1;
const DIR_KIND: u8 = 2;

/// Signed snapshot. Identity is the hash of [`Commit::canonical`], which uses UTC only.
/// A timezone change must not change the commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub parent: Option<Noun>,
    pub tree: Noun,
    pub title: String,
    pub why: String,
    pub what: Option<String>,
    pub how: Option<String>,
    pub context: Option<String>,
    pub role_descriptions: BTreeMap<String, String>,
    pub author: String,
    pub author_key: [u8; 32],
    pub timestamp_utc: i64,
    pub files: Vec<String>,
}

pub fn parse_role_description(value: &str) -> Result<(String, String), String> {
    let (role, description) = value.split_once('=').ok_or("utilisez ROLE=DESCRIPTION")?;
    let role = role.trim();
    let description = description.trim();
    if role.is_empty() || description.is_empty() {
        return Err("le rôle et sa description ne peuvent pas être vides".into());
    }
    Ok((role.to_string(), description.to_string()))
}

pub fn commit_repository(root: &Path, descriptions: Vec<(String, String)>) -> Result<(), String> {
    commit_inner(root, descriptions)
}

fn commit_inner(root: &Path, descriptions: Vec<(String, String)>) -> Result<(), String> {
    let ji = root.join(".ji");
    if !ji.exists() {
        return Err("not a repository (run ji init)".into());
    }

    let mut role_descriptions = BTreeMap::new();
    for (role, description) in descriptions {
        if role_descriptions
            .insert(role.clone(), description)
            .is_some()
        {
            return Err(format!("description en double pour le rôle : {role}"));
        }
    }
    let answers = prompt()?;
    let key = load_or_create_key(&ji.join("key"))?;
    let author_key = key.verifying_key().to_bytes();
    let parent = previous_commit(root);
    let tree = snapshot(root)?;
    let files = changed_files(root, parent.as_ref().map(|c| &c.1.tree), &tree)?;
    let timestamp_utc = Utc::now().timestamp_millis();

    let commit = Commit {
        parent: parent.as_ref().map(|c| c.0.clone()),
        tree,
        title: answers.title,
        why: answers.why,
        what: answers.what,
        how: answers.how,
        context: answers.context,
        role_descriptions,
        author: author_name(),
        author_key,
        timestamp_utc,
        files,
    };

    println!();
    info(&commit.title, "draft");
    println!("  pourquoi");
    justified(&commit.why);
    if let Some(what) = &commit.what {
        println!("  quoi");
        justified(what);
    }
    if let Some(how) = &commit.how {
        println!("  comment");
        justified(how);
    }
    for (role, description) in &commit.role_descriptions {
        println!("  rôle : {role}");
        justified(description);
    }
    let when = DateTime::from_timestamp_millis(commit.timestamp_utc)
        .map(|t| t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .unwrap_or_else(|| commit.timestamp_utc.to_string());
    println!("  qui    {}", commit.author);
    println!("  quand  {when}");
    println!("  où     {} fichier(s)", commit.files.len());
    println!();

    let accepted = Confirm::new("Créer ce commit ?")
        .with_default(true)
        .prompt()
        .map_err(prompt_err)?;
    if !accepted {
        info("Commit annulé.", "abort");
        return Ok(());
    }

    let body = commit.canonical();
    let noun = Noun::of(&body);
    let signature = key.sign(&body);
    store::write_object(root, &noun, &body).map_err(|e| e.to_string())?;
    store::write_signature(root, &noun, &signature.to_bytes()).map_err(|e| e.to_string())?;
    fs::write(ji.join("HEAD"), noun.as_ref()).map_err(|e| e.to_string())?;
    info("Commit créé.", &hex(&noun));
    Ok(())
}

struct Answers {
    title: String,
    why: String,
    what: Option<String>,
    how: Option<String>,
    context: Option<String>,
}

fn prompt() -> Result<Answers, String> {
    let title = Text::new("Titre")
        .with_validator(required)
        .with_help_message("résumé court du changement")
        .prompt()
        .map_err(prompt_err)?;
    let why = Editor::new("Pourquoi")
        .with_validator(required)
        .with_help_message("e : ouvrir l'éditeur ; décrivez le besoin ou le problème")
        .prompt()
        .map_err(prompt_err)?;
    Ok(Answers {
        title: title.trim().to_string(),
        why: why.trim().to_string(),
        what: optional("Quoi")?,
        how: optional("Comment")?,
        context: optional("Contexte")?,
    })
}

fn required(input: &str) -> Result<Validation, inquire::error::CustomUserError> {
    Ok(if input.trim().is_empty() {
        Validation::Invalid(ErrorMessage::from("obligatoire"))
    } else {
        Validation::Valid
    })
}

fn optional(label: &str) -> Result<Option<String>, String> {
    match Editor::new(label)
        .with_help_message("e : ouvrir l'éditeur ; entrée ou échap pour passer")
        .prompt_skippable()
        .map_err(prompt_err)?
    {
        Some(value) if !value.trim().is_empty() => Ok(Some(value.trim().to_string())),
        _ => Ok(None),
    }
}

fn prompt_err(err: inquire::InquireError) -> String {
    match err {
        inquire::InquireError::OperationCanceled | inquire::InquireError::OperationInterrupted => {
            "annulé".into()
        }
        other => other.to_string(),
    }
}

fn author_name() -> String {
    std::env::var("JI_AUTHOR")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "unknown".into())
}

fn load_or_create_key(path: &Path) -> Result<SigningKey, String> {
    if path.exists() {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let bytes: [u8; 32] = bytes
            .try_into()
            .map_err(|_| "clé Ed25519 illisible dans .ji/key".to_string())?;
        return Ok(SigningKey::from_bytes(&bytes));
    }
    let key = SigningKey::generate(&mut OsRng);
    fs::write(path, key.to_bytes()).map_err(|e| e.to_string())?;
    set_private(&path.to_path_buf())?;
    Ok(key)
}

fn set_private(path: &PathBuf) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn previous_commit(root: &Path) -> Option<(Noun, Commit)> {
    let noun = read_noun(&root.join(".ji/HEAD"))?;
    let body = store::read_object(root, &noun)?;
    let commit = Commit::decode(&body)?;
    Some((noun, commit))
}

impl Commit {
    pub fn canonical(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(if self.role_descriptions.is_empty() {
            COMMIT_MAGIC
        } else {
            COMMIT_ROLE_MAGIC
        });
        match &self.parent {
            Some(parent) => {
                out.push(1);
                out.extend_from_slice(parent.as_ref());
            }
            None => {
                out.push(0);
                out.extend_from_slice(&[0; 32]);
            }
        }
        out.extend_from_slice(self.tree.as_ref());
        out.extend_from_slice(&self.timestamp_utc.to_le_bytes());
        out.extend_from_slice(&self.author_key);
        push_str(&mut out, &self.author);
        push_str(&mut out, &self.title);
        push_str(&mut out, &self.why);
        push_str(&mut out, self.what.as_deref().unwrap_or(""));
        push_str(&mut out, self.how.as_deref().unwrap_or(""));
        push_str(&mut out, self.context.as_deref().unwrap_or(""));
        let mut files = self.files.clone();
        files.sort();
        out.extend_from_slice(&(files.len() as u32).to_le_bytes());
        for file in &files {
            push_str(&mut out, file);
        }
        if !self.role_descriptions.is_empty() {
            out.extend_from_slice(&(self.role_descriptions.len() as u32).to_le_bytes());
            for (role, description) in &self.role_descriptions {
                push_str(&mut out, role);
                push_str(&mut out, description);
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 4 + 1 + 32 + 32 + 8 + 32
            || (&bytes[..4] != COMMIT_MAGIC && &bytes[..4] != COMMIT_ROLE_MAGIC)
        {
            return None;
        }
        let has_roles = &bytes[..4] == COMMIT_ROLE_MAGIC;
        let mut rest = &bytes[4..];
        let flag = take_u8(&mut rest)?;
        let parent_bytes: [u8; 32] = take_array(&mut rest)?;
        let parent = if flag == 1 {
            Some(Noun::from_bytes(&parent_bytes)?)
        } else if flag == 0 {
            None
        } else {
            return None;
        };
        let tree_bytes: [u8; 32] = take_array(&mut rest)?;
        let tree = Noun::from_bytes(&tree_bytes)?;
        let timestamp_bytes: [u8; 8] = take_array(&mut rest)?;
        let timestamp_utc = i64::from_le_bytes(timestamp_bytes);
        let author_key: [u8; 32] = take_array(&mut rest)?;
        let author = take_str(&mut rest)?;
        let title = take_str(&mut rest)?;
        let why = take_str(&mut rest)?;
        let what = empty_as_none(take_str(&mut rest)?);
        let how = empty_as_none(take_str(&mut rest)?);
        let context = empty_as_none(take_str(&mut rest)?);
        let count = u32::from_le_bytes(take_array(&mut rest)?) as usize;
        if count > 1_000_000 {
            return None;
        }
        let mut files = Vec::with_capacity(count);
        for _ in 0..count {
            files.push(take_str(&mut rest)?);
        }
        let mut role_descriptions = BTreeMap::new();
        if has_roles {
            let count = u32::from_le_bytes(take_array(&mut rest)?) as usize;
            if count == 0 || count > 1_000_000 {
                return None;
            }
            for _ in 0..count {
                let role = take_str(&mut rest)?;
                let description = take_str(&mut rest)?;
                if role.trim().is_empty()
                    || description.trim().is_empty()
                    || role_descriptions.insert(role, description).is_some()
                {
                    return None;
                }
            }
        }
        if !rest.is_empty() || title.is_empty() || why.is_empty() {
            return None;
        }
        Some(Self {
            parent,
            tree,
            title,
            why,
            what,
            how,
            context,
            role_descriptions,
            author,
            author_key,
            timestamp_utc,
            files,
        })
    }

    pub fn verify(&self, body: &[u8], signature: &[u8]) -> bool {
        let Ok(key) = VerifyingKey::from_bytes(&self.author_key) else {
            return false;
        };
        let Ok(signature) = Signature::from_slice(signature) else {
            return false;
        };
        key.verify(body, &signature).is_ok()
    }
}

pub fn load_verified(root: &Path, noun: &Noun) -> Option<(Commit, bool)> {
    let body = store::read_object(root, noun)?;
    let commit = Commit::decode(&body)?;
    let signed = store::read_signature(root, noun).is_some_and(|sig| commit.verify(&body, &sig));
    Some((commit, signed))
}

fn snapshot(root: &Path) -> Result<Noun, String> {
    write_tree(root, root)
}

fn write_tree(repo: &Path, dir: &Path) -> Result<Noun, String> {
    let mut entries = Vec::new();
    let read = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in read {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| format!("nom de fichier non UTF-8 dans {}", dir.display()))?;
        if ignored(&name) {
            continue;
        }
        let meta = entry.metadata().map_err(|e| e.to_string())?;
        if meta.file_type().is_symlink() {
            continue;
        }
        let noun = if meta.is_dir() {
            write_tree(repo, &entry.path())?
        } else if meta.is_file() {
            let bytes = fs::read(entry.path()).map_err(|e| e.to_string())?;
            let noun = Noun::of(&bytes);
            store::write_object(repo, &noun, &bytes).map_err(|e| e.to_string())?;
            noun
        } else {
            continue;
        };
        entries.push((name, if meta.is_dir() { DIR_KIND } else { FILE_KIND }, noun));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let body = encode_tree(&entries);
    let noun = Noun::of(&body);
    store::write_object(repo, &noun, &body).map_err(|e| e.to_string())?;
    Ok(noun)
}

fn ignored(name: &str) -> bool {
    matches!(name, ".ji" | ".git" | "target")
}

fn encode_tree(entries: &[(String, u8, Noun)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(TREE_MAGIC);
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (name, kind, noun) in entries {
        out.push(*kind);
        let bytes = name.as_bytes();
        out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(bytes);
        out.extend_from_slice(noun.as_ref());
    }
    out
}

fn decode_tree(bytes: &[u8]) -> Option<Vec<(String, u8, Noun)>> {
    if bytes.len() < 8 || &bytes[..4] != TREE_MAGIC {
        return None;
    }
    let count = u32::from_le_bytes(bytes[4..8].try_into().ok()?) as usize;
    let mut rest = &bytes[8..];
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let kind = take_u8(&mut rest)?;
        if (kind != FILE_KIND && kind != DIR_KIND) || rest.len() < 2 {
            return None;
        }
        let len = u16::from_le_bytes(rest[..2].try_into().ok()?) as usize;
        rest = &rest[2..];
        if len == 0 || len > 4096 || rest.len() < len + 32 {
            return None;
        }
        let name = std::str::from_utf8(&rest[..len]).ok()?.to_string();
        rest = &rest[len..];
        let noun = Noun::from_bytes(&rest[..32])?;
        rest = &rest[32..];
        entries.push((name, kind, noun));
    }
    if rest.is_empty() { Some(entries) } else { None }
}

fn changed_files(root: &Path, parent: Option<&Noun>, tree: &Noun) -> Result<Vec<String>, String> {
    let mut next = BTreeMap::new();
    let mut prev = BTreeMap::new();
    collect_files(root, tree, "", &mut next)?;
    if let Some(parent) = parent {
        collect_files(root, parent, "", &mut prev)?;
    }
    let mut changed: Vec<String> = next
        .iter()
        .filter(|(path, noun)| prev.get(*path) != Some(*noun))
        .map(|(path, _)| path.clone())
        .collect();
    changed.extend(
        prev.keys()
            .filter(|path| !next.contains_key(*path))
            .cloned(),
    );
    changed.sort();
    Ok(changed)
}

fn collect_files(
    root: &Path,
    tree: &Noun,
    prefix: &str,
    out: &mut BTreeMap<String, Noun>,
) -> Result<(), String> {
    let bytes = store::read_object(root, tree)
        .ok_or_else(|| "arbre introuvable dans .ji/objects".to_string())?;
    let entries = decode_tree(&bytes).ok_or_else(|| "arbre illisible".to_string())?;
    for (name, kind, noun) in entries {
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if kind == DIR_KIND {
            collect_files(root, &noun, &path, out)?;
        } else {
            out.insert(path, noun);
        }
    }
    Ok(())
}

fn push_str(out: &mut Vec<u8>, value: &str) {
    let bytes = value.as_bytes();
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn take_u8(input: &mut &[u8]) -> Option<u8> {
    let byte = *input.first()?;
    *input = &input[1..];
    Some(byte)
}

fn take_array<const N: usize>(input: &mut &[u8]) -> Option<[u8; N]> {
    let bytes = input.get(..N)?;
    let array = bytes.try_into().ok()?;
    *input = &input[N..];
    Some(array)
}

fn take_str(input: &mut &[u8]) -> Option<String> {
    let len = u32::from_le_bytes(take_array(input)?) as usize;
    if len > 1_000_000 || input.len() < len {
        return None;
    }
    let text = std::str::from_utf8(&input[..len]).ok()?.to_string();
    *input = &input[len..];
    Some(text)
}

fn empty_as_none(value: String) -> Option<String> {
    if value.is_empty() { None } else { Some(value) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Commit {
        Commit {
            parent: None,
            tree: Noun::of(b"tree"),
            title: "Empêcher les doublons".into(),
            why: "Un même email pouvait créer plusieurs comptes.".into(),
            what: None,
            how: Some("Vérification avant insertion.".into()),
            context: None,
            role_descriptions: BTreeMap::new(),
            author: "ada".into(),
            author_key: [7; 32],
            timestamp_utc: 1_700_000_000_000,
            files: vec!["src/user.rs".into()],
        }
    }

    #[test]
    fn commit_roundtrip_ignores_timezone() {
        let commit = sample();
        assert!(commit.canonical().starts_with(COMMIT_MAGIC));
        let decoded = Commit::decode(&commit.canonical()).unwrap();
        assert_eq!(decoded, commit);
        assert_eq!(decoded.canonical(), commit.canonical());
    }

    #[test]
    fn role_descriptions_roundtrip_and_are_signed() {
        let key = SigningKey::from_bytes(&[9; 32]);
        let mut commit = sample();
        commit.author_key = key.verifying_key().to_bytes();
        commit
            .role_descriptions
            .insert("designer".into(), "Formulaire mis à jour.".into());
        commit
            .role_descriptions
            .insert("dev".into(), "Validation ajoutée.".into());
        let body = commit.canonical();
        assert!(body.starts_with(COMMIT_ROLE_MAGIC));
        assert_eq!(Commit::decode(&body), Some(commit.clone()));
        let signature = key.sign(&body).to_bytes();
        assert!(commit.verify(&body, &signature));
        commit
            .role_descriptions
            .insert("dev".into(), "Autre texte.".into());
        assert!(!commit.verify(&commit.canonical(), &signature));
        assert!(Commit::decode(&body[..body.len() - 1]).is_none());
    }

    #[test]
    fn role_description_requires_role_and_text() {
        assert_eq!(
            parse_role_description(" dev = Texte = détail ").unwrap(),
            ("dev".into(), "Texte = détail".into())
        );
        for value in ["dev", "=texte", "dev= ", " =texte"] {
            assert!(parse_role_description(value).is_err());
        }
    }

    #[test]
    fn required_prompt_rejects_whitespace() {
        assert!(matches!(required(" \n\t").unwrap(), Validation::Invalid(_)));
        assert!(matches!(
            required(" une raison ").unwrap(),
            Validation::Valid
        ));
    }

    #[test]
    fn signature_verifies_and_rejects_tampering() {
        let key = SigningKey::from_bytes(&[9; 32]);
        let mut commit = sample();
        commit.author_key = key.verifying_key().to_bytes();
        let body = commit.canonical();
        let signature = key.sign(&body).to_bytes();
        assert!(commit.verify(&body, &signature));
        let mut tampered = body.clone();
        tampered[20] ^= 1;
        assert!(!commit.verify(&tampered, &signature));
    }
}
