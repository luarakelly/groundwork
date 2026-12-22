//! The project folder on disk. Text is written with LF line endings.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use groundwork_contracts::Workspace;

pub struct Folder {
    root: PathBuf,
}

impl Folder {
    pub fn new(root: PathBuf) -> Folder {
        Folder { root }
    }
}

impl Workspace for Folder {
    fn root(&self) -> &Path {
        &self.root
    }

    fn read(&self, rel: &str) -> Option<String> {
        fs::read_to_string(self.root.join(rel)).ok()
    }

    fn write(&self, rel: &str, text: &str) -> Result<()> {
        let path = self.root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        fs::write(&path, text.replace("\r\n", "\n")).with_context(|| format!("writing {}", path.display()))
    }

    fn exists(&self, rel: &str) -> bool {
        self.root.join(rel).exists()
    }

    fn remove(&self, rel: &str) -> Result<()> {
        let path = self.root.join(rel);
        match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(e).with_context(|| format!("deleting {}", path.display()))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_create_folders() {
        let dir = tempfile::tempdir().unwrap();
        let ws = Folder::new(dir.path().to_path_buf());
        ws.write("a/b/c.md", "x\r\ny\n").unwrap();
        assert_eq!(ws.read("a/b/c.md").as_deref(), Some("x\ny\n"));
        assert!(ws.exists("a/b"));
        ws.remove("a/b/c.md").unwrap();
        ws.remove("a/b/c.md").unwrap();
        assert!(!ws.exists("a/b/c.md"));
    }
}
