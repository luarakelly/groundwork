//! Your editor: `$VISUAL`, then `$EDITOR`, then VS Code (`code --wait`), then Notepad or vi.

use std::fs;
use std::process::Command;

use anyhow::{Context, Result, bail};
use groundwork_contracts::Editor;

pub struct SystemEditor;

fn command() -> Vec<String> {
    let from_env = std::env::var("VISUAL").or_else(|_| std::env::var("EDITOR")).ok().filter(|s| !s.trim().is_empty());
    if let Some(cmd) = from_env {
        return cmd.split_whitespace().map(str::to_string).collect();
    }
    if Command::new("code").arg("--version").output().is_ok_and(|o| o.status.success()) {
        return vec!["code".into(), "--wait".into()];
    }
    if cfg!(windows) { vec!["notepad".into()] } else { vec!["vi".into()] }
}

impl Editor for SystemEditor {
    fn edit(&self, text: &str) -> Result<String> {
        let path = std::env::temp_dir().join(format!("groundwork-tree-{}.txt", std::process::id()));
        fs::write(&path, text)?;
        let cmd = command();
        let status = Command::new(&cmd[0])
            .args(&cmd[1..])
            .arg(&path)
            .status()
            .with_context(|| format!("opening your editor ({}): set VISUAL or EDITOR", cmd[0]))?;
        if !status.success() {
            bail!("your editor ({}) exited with {status}", cmd[0]);
        }
        let edited = fs::read_to_string(&path)?;
        let _ = fs::remove_file(&path);
        Ok(edited)
    }
}
