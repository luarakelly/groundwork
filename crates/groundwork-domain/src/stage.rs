//! A stage, as its file in `catalog/stages/` describes it: questions, outputs and a gate.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Stage {
    pub id: String,
    pub number: u32,
    pub title: String,
    #[serde(default)]
    pub intro: String,
    #[serde(default)]
    pub questions: Vec<Question>,
    #[serde(default)]
    pub outputs: Vec<Output>,
    #[serde(default)]
    pub gate: Gate,
    /// Stage 8: the suggested tree opens in your editor.
    #[serde(default)]
    pub tree: bool,
    /// `tools` (the research answer) or `stacks` (the chosen stacks): look their versions up.
    #[serde(default)]
    pub lookup_versions: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum QuestionKind {
    Select,
    Multiselect,
    #[default]
    Text,
    Number,
    Confirm,
    List,
    Group,
}

/// What a text answer, or each line of a list, must look like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// A real day, as YYYY-MM-DD.
    Date,
    /// Starts with what someone does: `books a service`, not `the booking`.
    Verbs,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Question {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: QuestionKind,
    pub message: String,
    /// One line under the question, always shown.
    #[serde(default)]
    pub help: Option<String>,
    /// Why the question is asked: shown when you answer `?`.
    #[serde(default)]
    pub explain: Option<String>,
    /// An example answer: shown when you answer `?`.
    #[serde(default)]
    pub example: Option<String>,
    #[serde(default)]
    pub format: Option<Format>,
    /// A list or multiselect where you can add your own lines next to the options.
    #[serde(default)]
    pub extras: bool,
    /// Options suggested from your earlier answers: `patterns`, `unknowns` (catalog/suggest/) or
    /// `actions` (from the roles), each pre-checked when it fits well.
    #[serde(default)]
    pub suggest: Option<String>,
    /// The option recommended from your earlier answers: `database`, `database-stack`, `platform`, `server`, `host`.
    #[serde(default)]
    pub recommend: Option<String>,
    #[serde(default)]
    pub options: Vec<Choice>,
    /// `use_cases`, `stories`, `stacks:<part>` or `hosts`: options built from earlier answers or the catalog.
    #[serde(default)]
    pub options_from: Option<String>,
    #[serde(default)]
    pub recommended: Option<String>,
    #[serde(default)]
    pub default: Option<Value>,
    #[serde(default)]
    pub default_from: Option<DefaultFrom>,
    #[serde(default = "yes")]
    pub required: bool,
    #[serde(default)]
    pub max_length: Option<usize>,
    #[serde(default)]
    pub pattern: Option<String>,
    /// For a group: ask "add another?" after each one.
    #[serde(default)]
    pub repeat: bool,
    #[serde(default)]
    pub item_label: Option<String>,
    #[serde(default)]
    pub fields: Vec<Question>,
    #[serde(default)]
    pub when: Option<Condition>,
    /// The answer must differ from the same field in the other items of the group.
    #[serde(default)]
    pub unique: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DefaultFrom {
    /// `<stage>.<id>`, or a sibling field's id inside a group.
    pub answer: String,
    #[serde(default)]
    pub filter: Option<String>,
}

/// Ask a question only when an earlier answer allows it.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Condition {
    pub answer: String,
    #[serde(default)]
    pub equals: Option<Value>,
    #[serde(default, rename = "in")]
    pub any_of: Option<Vec<Value>>,
    #[serde(default)]
    pub contains: Option<Value>,
    #[serde(default)]
    pub not_equals: Option<Value>,
    /// The answer (a list) holds at least one of these.
    #[serde(default)]
    pub contains_any: Option<Vec<Value>>,
}

impl Condition {
    /// Whether the condition holds for `value`, the answer it names (`Null` when unanswered).
    pub fn holds_for(&self, value: &Value) -> bool {
        if let Some(expected) = &self.equals
            && value != expected
        {
            return false;
        }
        if let Some(options) = &self.any_of
            && !options.contains(value)
        {
            return false;
        }
        if let Some(item) = &self.contains
            && !matches!(value, Value::Array(items) if items.contains(item))
        {
            return false;
        }
        if let Some(other) = &self.not_equals
            && value == other
        {
            return false;
        }
        if let Some(wanted) = &self.contains_any
            && !matches!(value, Value::Array(items) if wanted.iter().any(|w| items.contains(w)))
        {
            return false;
        }
        true
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Output {
    /// A file in `catalog/docs/`.
    pub template: String,
    /// Where it's written; a template itself.
    pub path: String,
    /// A dotted path into the context: render once per item, with the item as `item`.
    #[serde(default)]
    pub each: Option<String>,
    /// Only the part between groundwork's markers is groundwork's; the rest of the file is yours.
    #[serde(default)]
    pub section: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Gate {
    #[serde(default)]
    pub question: Option<String>,
    /// A gate groundwork checks itself: `foundation` runs `just check` and watches the first pipeline.
    #[serde(default)]
    pub check: Option<String>,
}

impl Question {
    /// The value an unasked question has, so every template can name every answer.
    pub fn empty_value(&self) -> Value {
        match self.kind {
            QuestionKind::Text | QuestionKind::Select => Value::String(String::new()),
            QuestionKind::Number | QuestionKind::Confirm => Value::Null,
            QuestionKind::Multiselect | QuestionKind::List => Value::Array(vec![]),
            QuestionKind::Group if self.repeat => Value::Array(vec![]),
            QuestionKind::Group => Value::Object(Default::default()),
        }
    }

    /// The index of the recommended option, if there is one.
    pub fn recommended_index(&self, choices: &[Choice]) -> Option<usize> {
        let recommended = self.recommended.as_deref()?;
        choices.iter().position(|c| c.value == recommended)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn conditions_compare_answers() {
        let c =
            Condition { answer: "options.platform".into(), any_of: Some(vec![json!("web-app")]), ..Default::default() };
        assert!(c.holds_for(&json!("web-app")));
        assert!(!c.holds_for(&json!("server")));

        let not_server = Condition { answer: "x".into(), not_equals: Some(json!("server")), ..Default::default() };
        assert!(not_server.holds_for(&json!("web-app")));
        assert!(!not_server.holds_for(&json!("server")));

        let has = Condition { answer: "x".into(), contains: Some(json!("a")), ..Default::default() };
        assert!(has.holds_for(&json!(["a", "b"])));
        assert!(!has.holds_for(&json!("a")));

        let any =
            Condition { answer: "x".into(), contains_any: Some(vec![json!("b"), json!("c")]), ..Default::default() };
        assert!(any.holds_for(&json!(["a", "c"])));
        assert!(!any.holds_for(&json!(["a"])));
    }

    #[test]
    fn unasked_questions_have_empty_values() {
        let q = |kind, repeat| Question { id: "q".into(), kind, repeat, required: true, ..Default::default() };
        assert_eq!(q(QuestionKind::Text, false).empty_value(), json!(""));
        assert_eq!(q(QuestionKind::Confirm, false).empty_value(), Value::Null);
        assert_eq!(q(QuestionKind::List, false).empty_value(), json!([]));
        assert_eq!(q(QuestionKind::Group, true).empty_value(), json!([]));
        assert_eq!(q(QuestionKind::Group, false).empty_value(), json!({}));
    }
}
