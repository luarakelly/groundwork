//! `groundwork doctor`: the tools groundwork runs, and where its catalog comes from.

use crate::Ports;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub tool: &'static str,
    pub needed_for: &'static str,
    /// Its version line, or `None` when it isn't installed.
    pub found: Option<String>,
    pub required: bool,
}

const TOOLS: [(&str, &[&str], &str, bool); 7] = [
    ("git", &["--version"], "the repository", true),
    ("just", &["--version"], "every task, and the foundation gate", true),
    ("gh", &["--version"], "creating the GitHub repository and watching the pipeline", false),
    ("uv", &["--version"], "Python stacks", false),
    ("pnpm", &["--version"], "JavaScript stacks", false),
    ("docker", &["--version"], "building the image the host runs", false),
    ("act", &["--version"], "running the pipeline locally", false),
];

pub fn doctor(ports: &Ports) -> (Vec<Check>, String, Vec<String>) {
    let dir = ports.workspace.root();
    let checks = TOOLS
        .iter()
        .map(|&(tool, args, needed_for, required)| Check {
            tool,
            needed_for,
            found: ports.commands.capture(dir, tool, args).map(|s| s.lines().next().unwrap_or("").trim().to_string()),
            required,
        })
        .collect();
    let mut warnings = Vec::new();
    if std::env::var_os("PYTHONHOME").is_some() {
        warnings.push(
            "PYTHONHOME is set: the Python uv installs may fail to start (\"No module named 'encodings'\"). \
             Unset it for projects that use uv."
                .to_string(),
        );
    }
    (checks, ports.catalog.describe(), warnings)
}
