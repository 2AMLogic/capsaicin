//! SHA-256 helpers and the content digest that pins a materialized source tree.

use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};

/// SHA-256 of `bytes`, lowercase hex.
pub fn sha256_bytes(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// SHA-256 of the file at `path`, lowercase hex.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 1 << 16];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex(&hasher.finalize()))
}

/// Whether `s` is 64 lowercase hex digits (a SHA-256 in the manifest's form).
pub fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// SHA-256 over every entry under `dir`, excluding `.git` directories: one
/// `"path\0content-sha256\n"` line per entry, sorted by slash-separated
/// relative path. A regular file contributes its bytes; a symbolic link
/// contributes its target path, read as text, and is not followed. The digest
/// therefore changes with a file's content, its path or its addition or
/// removal, and nothing else (not modes, not mtimes).
pub fn tree_digest(dir: &Path) -> io::Result<String> {
    let mut entries = Vec::new();
    collect(dir, Path::new(""), &mut entries)?;
    entries.sort();
    let mut hasher = Sha256::new();
    for (path, digest) in &entries {
        hasher.update(path.as_bytes());
        hasher.update(b"\0");
        hasher.update(digest.as_bytes());
        hasher.update(b"\n");
    }
    Ok(hex(&hasher.finalize()))
}

fn collect(root: &Path, rel: &Path, out: &mut Vec<(String, String)>) -> io::Result<()> {
    let mut children: Vec<PathBuf> = fs::read_dir(root.join(rel))?
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|e| e.path())
        .collect();
    children.sort();
    for child in children {
        let child_rel = rel.join(child.file_name().unwrap_or_default());
        let meta = match child.symlink_metadata() {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        let file_type = meta.file_type();
        let content = if file_type.is_symlink() {
            let target = fs::read_link(&child)?;
            let mut bytes = b"link:".to_vec();
            bytes.extend_from_slice(target.to_string_lossy().as_bytes());
            bytes
        } else if file_type.is_dir() {
            if child.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            collect(root, &child_rel, out)?;
            continue;
        } else {
            fs::read(&child)?
        };
        out.push((
            child_rel.to_string_lossy().replace('\\', "/"),
            sha256_bytes(&content),
        ));
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}
