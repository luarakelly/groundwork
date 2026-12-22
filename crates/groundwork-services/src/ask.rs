//! Asking a stage's questions: conditions, defaults, options built from earlier answers, groups.

use anyhow::{Result, anyhow};
use groundwork_contracts::Prompter;
use groundwork_domain::answers::{lookup, validate};
use groundwork_domain::catalog::Catalog;
use groundwork_domain::features;
use groundwork_domain::stage::{Choice, Question, QuestionKind, Stage};
use groundwork_domain::text::slug;
use serde_json::{Map, Value, json};

use crate::context::{answers_by_key, parts};

/// What a question can see: every answer so far (by stage key), the stage being asked, and `parts`.
pub struct Scope<'a> {
    pub catalog: &'a Catalog,
    pub root: Value,
}

impl<'a> Scope<'a> {
    pub fn new(catalog: &'a Catalog, answers: &Map<String, Value>) -> Scope<'a> {
        let mut root = Value::Object(answers_by_key(catalog, answers));
        root["parts"] = json!(parts(&root["options"]));
        Scope { catalog, root }
    }

    /// Records an answer of the stage being asked, so later questions see it.
    fn set(&mut self, stage_key: &str, id: &str, value: Value) {
        self.root[stage_key][id] = value;
        if stage_key == "options" {
            self.root["parts"] = json!(parts(&self.root["options"]));
        }
    }
}

pub fn ask_stage(prompter: &mut dyn Prompter, stage: &Stage, scope: &mut Scope) -> Result<Value> {
    let key = groundwork_domain::stage_key(&stage.id);
    let mut out = Map::new();
    prompter.say(&format!("\n{} · {}\n{}\n", stage.number, stage.title, stage.intro));
    for q in &stage.questions {
        let value = match &q.when {
            Some(cond) if !cond.holds_for(lookup(&scope.root, &cond.answer).unwrap_or(&Value::Null)) => q.empty_value(),
            _ => ask(prompter, stage, q, scope, None)?,
        };
        scope.set(&key, &q.id, value.clone());
        out.insert(q.id.clone(), value);
    }
    Ok(Value::Object(out))
}

fn choices(q: &Question, scope: &Scope) -> Result<Vec<Choice>> {
    let Some(from) = &q.options_from else { return Ok(q.options.clone()) };
    let root = &scope.root;
    let pairs = |list: Vec<(String, String)>| -> Vec<Choice> {
        list.into_iter().map(|(value, label)| Choice { value, label }).collect()
    };
    let derived = || {
        let mvp: Vec<String> = vec![];
        features::derive(&root["use_cases"], &root["user_stories"], &mvp)
    };
    Ok(match from.as_str() {
        "use_cases" => pairs(features::use_case_choices(&derived()?)),
        "stories" => pairs(features::story_choices(&derived()?)),
        "hosts" => {
            let parts = serde_json::from_value(root["parts"].clone()).unwrap_or_default();
            scope.catalog.hosts_for(&parts)
        }
        other => match other.strip_prefix("stacks:") {
            Some(part) => {
                let platform = root["options"]["platform"].as_str().unwrap_or("");
                let chosen: Vec<&str> = ["client", "server", "database"]
                    .iter()
                    .filter_map(|p| root["stack"][*p].as_str())
                    .filter(|s| !s.is_empty())
                    .collect();
                scope.catalog.stacks_for(part, platform, &chosen)
            }
            None => return Err(anyhow!("{}: unknown options_from {other}", q.id)),
        },
    })
}

fn default_text(q: &Question, scope: &Scope, group_item: Option<&Map<String, Value>>) -> Option<String> {
    if let Some(from) = &q.default_from {
        let source = match group_item {
            Some(item) if !from.answer.contains('.') => item.get(&from.answer).cloned(),
            _ => lookup(&scope.root, &from.answer).cloned(),
        };
        let text = source.as_ref().and_then(Value::as_str).unwrap_or("").to_string();
        return Some(match from.filter.as_deref() {
            Some("slug") => slug(&text),
            _ => text,
        });
    }
    match &q.default {
        Some(Value::String(s)) => Some(s.clone()),
        _ => None,
    }
}

fn ask(
    prompter: &mut dyn Prompter,
    stage: &Stage,
    q: &Question,
    scope: &mut Scope,
    group_item: Option<&Map<String, Value>>,
) -> Result<Value> {
    loop {
        let value = match q.kind {
            QuestionKind::Select => {
                let options = choices(q, scope)?;
                if options.is_empty() {
                    prompter.say(&format!("Nothing fits \"{}\" yet: skipped.", q.message));
                    return Ok(json!(""));
                }
                let mut options = options;
                if !q.required {
                    options.push(Choice { value: String::new(), label: "None".into() });
                }
                let default = q.recommended_index(&options);
                json!(prompter.select(q, &options, default)?)
            }
            QuestionKind::Multiselect => {
                let options = choices(q, scope)?;
                if options.is_empty() {
                    return Ok(json!([]));
                }
                json!(prompter.multiselect(q, &options, &[])?)
            }
            QuestionKind::Confirm => {
                let default = q.default.as_ref().and_then(Value::as_bool).unwrap_or(false);
                json!(prompter.confirm(&q.message, default)?)
            }
            QuestionKind::Text | QuestionKind::Number => {
                let default = default_text(q, scope, group_item);
                let check = |input: &str| validate(stage, q, &json!(input)).err().map(|e| e.to_string());
                json!(prompter.text(q, default.as_deref(), &check)?.trim())
            }
            QuestionKind::List => {
                let defaults: Vec<String> = match &q.default {
                    Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
                    _ => vec![],
                };
                json!(prompter.list(q, &defaults)?)
            }
            QuestionKind::Group => ask_group(prompter, stage, q, scope)?,
        };
        match validate(stage, q, &value) {
            Ok(()) => return Ok(value),
            Err(e) => prompter.say(&format!("{e}. Again:")),
        }
    }
}

fn ask_group(prompter: &mut dyn Prompter, stage: &Stage, q: &Question, scope: &mut Scope) -> Result<Value> {
    let label = q.item_label.clone().unwrap_or_else(|| "item".into());
    let mut items: Vec<Value> = Vec::new();
    let key = groundwork_domain::stage_key(&stage.id);
    loop {
        prompter.say(&format!("{} · {} {}", q.message, label, items.len() + 1));
        let mut item = Map::new();
        for field in &q.fields {
            let v = ask(prompter, stage, field, scope, Some(&item))?;
            item.insert(field.id.clone(), v);
        }
        items.push(Value::Object(item));
        if q.repeat {
            // Later questions in this stage (and nested groups) see the items so far.
            scope.set(&key, &q.id, Value::Array(items.clone()));
        }
        if !q.repeat || !prompter.confirm(&format!("Add another {label}?"), false)? {
            break;
        }
    }
    Ok(if q.repeat { Value::Array(items) } else { items.pop().unwrap_or(json!({})) })
}
