//! The ports. Each has one real adapter in groundwork-adapters.

use std::path::Path;

use anyhow::Result;
use groundwork_domain::labels::Labels;
use groundwork_domain::stage::{Choice, Question};
use serde_json::Value;

/// Where an answer leaves you: answered, or back to the question before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step<T> {
    Answer(T),
    Back,
}

impl<T> Step<T> {
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Step<U> {
        match self {
            Step::Answer(v) => Step::Answer(f(v)),
            Step::Back => Step::Back,
        }
    }
}

/// The end of a stage: save it, change one answer (by its row), or stop and continue later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Review {
    Save,
    Change(usize),
    Stop,
}

/// A check of one typed line or a whole answer: the problem, or `None` when it's fine.
pub type Check<'a, T> = &'a dyn Fn(&T) -> Option<String>;

/// The terminal, or anything that asks the questions. `can_go_back` says whether there's a
/// question before this one; each question can show its `explain` and `example` when asked.
pub trait Prompter {
    fn select(
        &mut self,
        q: &Question,
        choices: &[Choice],
        current: Option<usize>,
        can_go_back: bool,
    ) -> Result<Step<String>>;
    /// Options to check (those in `checked` start checked) and, with `q.extras`, lines of your own:
    /// a new empty line appears after each one. `line` checks a typed line, `all` the whole answer.
    #[allow(clippy::too_many_arguments)]
    fn checklist(
        &mut self,
        q: &Question,
        choices: &[Choice],
        checked: &[usize],
        extras: &[String],
        line: Check<str>,
        all: Check<[String]>,
        can_go_back: bool,
    ) -> Result<Step<Vec<String>>>;
    fn text(
        &mut self,
        q: &Question,
        initial: Option<&str>,
        check: Check<str>,
        can_go_back: bool,
    ) -> Result<Step<String>>;
    fn yes_no(&mut self, q: &Question, current: bool, can_go_back: bool) -> Result<Step<bool>>;
    /// A plain yes or no outside the questions, such as "push main to GitHub?".
    fn confirm(&mut self, message: &str, default: bool) -> Result<bool>;
    /// The answers of a stage, one row each, under its gate question.
    fn review(&mut self, heading: &str, rows: &[(String, String)]) -> Result<Review>;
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
    /// Deletes a file; one that isn't there is fine.
    fn remove(&self, rel: &str) -> Result<()>;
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
