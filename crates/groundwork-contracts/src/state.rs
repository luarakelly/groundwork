//! `groundwork.yaml`: the answers, how far the stages went, and a hash of every file groundwork wrote.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const STATE_FILE: &str = "groundwork.yaml";
/// What groundwork last wrote, for the three-way merge. Git-ignored.
pub const BASE_DIR: &str = ".groundwork/base";
pub const FORMAT: u32 = 1;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ProjectState {
    /// The format of this file.
    pub groundwork: u32,
    /// The catalog version the files were written from.
    #[serde(default)]
    pub catalog: String,
    /// The last stage whose gate was passed; empty before the first.
    #[serde(default)]
    pub stage: String,
    /// One object per stage id (`use-cases`, as in the stage files).
    #[serde(default)]
    pub answers: Map<String, Value>,
    /// A stage's answers when you stopped at its review: asked again from there next time.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub drafts: Map<String, Value>,
    /// Path → the first 16 hex digits of the SHA-256 of what groundwork last wrote there.
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

impl ProjectState {
    pub fn new(catalog: &str) -> ProjectState {
        ProjectState { groundwork: FORMAT, catalog: catalog.to_string(), ..Default::default() }
    }
}
