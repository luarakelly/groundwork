//! The catalog: the one built into the program, with a folder of yours over it. A file in your
//! folder replaces the built-in file with the same path; a new file adds one.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use groundwork_contracts::CatalogStore;
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "$CARGO_MANIFEST_DIR/../../catalog"]
struct BuiltIn;

pub struct LayeredCatalog {
    overlay: Option<PathBuf>,
}

impl LayeredCatalog {
    /// `overlay`: your catalog folder, if it exists.
    pub fn new(overlay: Option<PathBuf>) -> LayeredCatalog {
        LayeredCatalog { overlay: overlay.filter(|p| p.is_dir()) }
    }

    /// Your catalog folder: `--catalog`, then `GROUNDWORK_CATALOG`, then `<config dir>/groundwork/catalog`.
    pub fn default_overlay(flag: Option<PathBuf>) -> Option<PathBuf> {
        use etcetera::BaseStrategy;
        flag.or_else(|| std::env::var_os("GROUNDWORK_CATALOG").map(PathBuf::from)).or_else(|| {
            etcetera::choose_base_strategy().ok().map(|s| s.config_dir().join("groundwork").join("catalog"))
        })
    }
}

fn walk(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(root, &path, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.insert(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

impl CatalogStore for LayeredCatalog {
    fn read(&self, path: &str) -> Option<String> {
        if let Some(dir) = &self.overlay
            && let Ok(text) = fs::read_to_string(dir.join(path))
        {
            return Some(text);
        }
        BuiltIn::get(path).map(|f| String::from_utf8_lossy(&f.data).into_owned())
    }

    fn list(&self, prefix: &str) -> Vec<String> {
        let mut out: BTreeSet<String> =
            BuiltIn::iter().filter(|p| p.starts_with(prefix)).map(|p| p.into_owned()).collect();
        if let Some(dir) = &self.overlay {
            let mut mine = BTreeSet::new();
            walk(dir, &dir.join(prefix), &mut mine);
            out.extend(mine);
        }
        out.into_iter().collect()
    }

    fn describe(&self) -> String {
        match &self.overlay {
            Some(dir) => format!("built in, with your folder {} over it", dir.display()),
            None => {
                "built in (make <config dir>/groundwork/catalog, or set GROUNDWORK_CATALOG, to add your own)".into()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_catalog_has_the_stages_and_stacks() {
        let c = LayeredCatalog::new(None);
        assert!(c.list("stages/").iter().any(|p| p == "stages/00-scope.yaml"));
        assert!(c.read("stacks/fastapi/stack.yaml").is_some_and(|t| t.contains("id: fastapi")));
    }

    #[test]
    fn your_folder_overrides_and_adds() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("stacks/fastapi")).unwrap();
        fs::write(dir.path().join("stacks/fastapi/stack.yaml"), "id: mine").unwrap();
        fs::create_dir_all(dir.path().join("stacks/mine")).unwrap();
        fs::write(dir.path().join("stacks/mine/stack.yaml"), "id: new").unwrap();
        let c = LayeredCatalog::new(Some(dir.path().to_path_buf()));
        assert_eq!(c.read("stacks/fastapi/stack.yaml").as_deref(), Some("id: mine"));
        assert!(c.list("stacks/").contains(&"stacks/mine/stack.yaml".to_string()));
    }
}
