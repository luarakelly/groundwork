//! Running git, gh, just and the rest as commands.

use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use groundwork_contracts::Commands;

pub struct Processes;

impl Commands for Processes {
    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<bool> {
        let status = Command::new(program)
            .args(args)
            .current_dir(dir)
            .status()
            .with_context(|| format!("running {program}: is it installed? (groundwork doctor)"))?;
        Ok(status.success())
    }

    fn capture(&self, dir: &Path, program: &str, args: &[&str]) -> Option<String> {
        let out = Command::new(program)
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }
}
