//! The ports. Each has one real adapter in groundwork-adapters.

use std::path::Path;

use anyhow::Result;
use groundwork_domain::labels::Labels;
use groundwork_domain::stage::{Choice, Question};
use serde_json::Value;

/// The terminal, or anything that asks the questions.
pub trait Prompter {
    fn select(&mut self, q: &Question, choices: &[Choice], default: Option<usize>) -> Result<String>;
    fn multiselect(&mut self, q: &Question, choices: &[Choice], defaults: &[usize]) -> Result<Vec<String>>;
    /// `validate` returns the problem with an input, or `None` when it's fine.
    fn text(
        &mut self,
        q: &Question,
        default: Option<&str>,
        validate: &dyn Fn(&str) -> Option<String>,
    ) -> Result<String>;
    fn confirm(&mut self, message: &str, default: bool) -> Result<bool>;
    /// One line per item; an empty line finishes.
    fn list(&mut self, q: &Question, defaults: &[String]) -> Result<Vec<String>>;
    /// A heading or a short message between questions.
    fn say(&mut self, text: &str);
}

/// The catalog: built into the program, with your catalog folder over it.
pub trait CatalogStore {
    fn read(&self, path: &str) -> Option<String>;
    /// Every file under `prefix` (a folder, ending in `/`), as paths from the catalog's root.
    fn list(&self, prefix: &str) -> Vec<String>;
    /// Where the catalog comes from, for `groundwork doctor`.
    fn describe(&self) -> String;
}

/// The project folder.
pub trait Workspace {
    fn root(&self) -> &Path;
    fn read(&self, rel: &str) -> Option<String>;
    fn write(&self, rel: &str, text: &str) -> Result<()>;
    fn exists(&self, rel: &str) -> bool;
}

/// The template engine. Templates see `ctx`, plus the filters `label`, `article` and `slug`.
pub trait Templates {
    fn render(&self, name: &str, source: &str, ctx: &Value, labels: &Labels) -> Result<String>;
}

/// YAML, for groundwork.yaml, answers files and the catalog.
pub trait Yaml {
    fn parse(&self, name: &str, text: &str) -> Result<Value>;
    fn write(&self, value: &Value) -> Result<String>;
}

/// npm, PyPI, crates.io and GitHub releases.
pub trait Registry {
    /// The latest stable version of `name` on `registry` (`npm`, `pypi`, `crates`, `github:<owner>/<repo>`).
    fn latest(&self, registry: &str, name: &str) -> Result<String>;
}

/// git, gh, just and the rest, run as commands.
pub trait Commands {
    /// Runs a command with its output shown; true when it succeeded.
    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<bool>;
    /// Runs a command quietly; its standard output when it succeeded, `None` otherwise or when it isn't installed.
    fn capture(&self, dir: &Path, program: &str, args: &[&str]) -> Option<String>;
}

/// Your editor, for the tree in stage 8.
pub trait Editor {
    fn edit(&self, text: &str) -> Result<String>;
}

pub trait Clock {
    /// Today, as YYYY-MM-DD.
    fn today(&self) -> String;
}
