//! The file tree: drawn as indented text for docs/filesystem.md and for your editor in stage 8,
//! and read back to see what you removed and added.

use std::collections::BTreeMap;

#[derive(Default)]
struct Node(BTreeMap<String, Node>);

/// The tree as lines: folders first, then files, two spaces per level, folders ending in `/`.
pub fn lines(paths: &[String]) -> Vec<String> {
    let mut root = Node::default();
    for p in paths {
        let mut node = &mut root;
        for part in p.split('/').filter(|s| !s.is_empty()) {
            node = node.0.entry(part.to_string()).or_default();
        }
    }
    let mut out = Vec::new();
    walk(&root, 0, &mut out);
    out
}

fn walk(node: &Node, depth: usize, out: &mut Vec<String>) {
    let mut names: Vec<&String> = node.0.keys().collect();
    names.sort_by_key(|n| (node.0[*n].0.is_empty(), n.to_lowercase()));
    for name in names {
        let child = &node.0[name];
        let folder = !child.0.is_empty();
        out.push(format!("{}{}{}", "  ".repeat(depth), name, if folder { "/" } else { "" }));
        walk(child, depth + 1, out);
    }
}

/// Reads indented lines back into paths. A line ending in `/` with nothing under it is an empty folder.
pub fn parse(text: &str) -> Vec<String> {
    let mut stack: Vec<(usize, String)> = Vec::new();
    let mut paths = Vec::new();
    let raw: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#')).collect();
    for (i, line) in raw.iter().enumerate() {
        let indent = line.len() - line.trim_start().len();
        let name = line.trim();
        while stack.last().is_some_and(|(d, _)| *d >= indent) {
            stack.pop();
        }
        let parent = stack.last().map(|(_, p)| p.clone()).unwrap_or_default();
        let path = format!("{parent}{name}");
        if let Some(folder) = name.strip_suffix('/') {
            let next_indent = raw.get(i + 1).map(|l| l.len() - l.trim_start().len()).unwrap_or(0);
            if next_indent <= indent {
                paths.push(format!("{parent}{folder}/"));
            }
            stack.push((indent, path));
        } else {
            paths.push(path);
        }
    }
    paths
}

/// What the edited tree removed (paths groundwork suggested that are gone) and added (new paths).
pub fn diff(suggested: &[String], edited: &[String]) -> (Vec<String>, Vec<String>) {
    let removed = suggested.iter().filter(|p| !edited.contains(p)).cloned().collect();
    let added = edited.iter().filter(|p| !suggested.contains(p)).cloned().collect();
    (removed, added)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn folders_come_first() {
        let l = lines(&paths(&["justfile", "docs/scope.md", "apps/lab/package.json", "README.md"]));
        assert_eq!(l, ["apps/", "  lab/", "    package.json", "docs/", "  scope.md", "justfile", "README.md"]);
    }

    #[test]
    fn lines_read_back_to_paths() {
        let original = paths(&["apps/lab/package.json", "docs/scope.md", "justfile"]);
        assert_eq!(parse(&lines(&original).join("\n")), original);
    }

    #[test]
    fn an_edit_is_removed_and_added_paths() {
        let suggested = paths(&["docs/scope.md", "render.yaml", "justfile"]);
        let edited = parse("docs/\n  scope.md\n  notes/\njustfile\n");
        let (removed, added) = diff(&suggested, &edited);
        assert_eq!(removed, ["render.yaml"]);
        assert_eq!(added, ["docs/notes/"]);
    }
}
