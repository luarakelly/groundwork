//! Asking a stage's questions: conditions, defaults, suggestions, groups, going back, and the
//! review at the end where any answer can be changed before the stage is saved.

use anyhow::{Result, anyhow};
use groundwork_contracts::{Prompter, Review, Step};
use groundwork_domain::answers::{is_empty, lookup, validate};
use groundwork_domain::catalog::Catalog;
use groundwork_domain::features;
use groundwork_domain::stage::{Choice, Question, QuestionKind, Stage};
use groundwork_domain::suggest::{rank, words};
use groundwork_domain::text::slug;
use serde_json::{Map, Value, json};

use crate::context::{answers_by_key, parts};
use crate::recommend::recommend;

/// A suggestion at least this likely starts checked.
const CHECKED_FROM: f64 = 0.5;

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

    /// Whether a question applies: its condition reads an earlier answer, or a sibling field.
    fn holds(&self, q: &Question, item: Option<&Map<String, Value>>) -> bool {
        let Some(cond) = &q.when else { return true };
        let value = match item {
            Some(item) if !cond.answer.contains('.') => item.get(&cond.answer).unwrap_or(&Value::Null),
            _ => lookup(&self.root, &cond.answer).unwrap_or(&Value::Null),
        };
        cond.holds_for(value)
    }
}

/// How a pass through the questions treats those already answered.
#[derive(Clone, Copy, PartialEq)]
enum Pass {
    /// Ask every question, showing its answer if it has one.
    All,
    /// Ask only the questions without an answer (new ones, or ones a change made apply).
    Missing,
    /// Ask this one, then only those without an answer.
    Change(usize),
}

/// A stage's answers: saved at its review, or kept as a draft because you stopped there.
#[derive(Debug, Clone, PartialEq)]
pub enum Asked {
    Saved(Value),
    Stopped(Value),
}

/// Asks a stage. With `previous` answers (`groundwork stage <id>`, or a draft), only what's missing
/// is asked and the review comes next, so you change just what's wrong.
pub fn ask_stage(
    prompter: &mut dyn Prompter,
    stage: &Stage,
    scope: &mut Scope,
    previous: Option<&Value>,
) -> Result<Asked> {
    let key = groundwork_domain::stage_key(&stage.id);
    let mut answers: Map<String, Value> = previous.and_then(Value::as_object).cloned().unwrap_or_default();
    for (id, v) in &answers {
        scope.set(&key, id, v.clone());
    }
    prompter.say(&format!("\n{} · {}\n{}\n", stage.number, stage.title, stage.intro));
    walk(prompter, stage, scope, &mut answers, if previous.is_some() { Pass::Missing } else { Pass::All })?;

    let heading = stage.gate.question.clone().unwrap_or_else(|| "Are these answers right?".into());
    loop {
        let problem = stage_problem(stage, scope);
        let shown: Vec<usize> =
            (0..stage.questions.len()).filter(|&i| scope.holds(&stage.questions[i], None)).collect();
        let rows: Vec<(String, String)> = shown
            .iter()
            .map(|&i| {
                let q = &stage.questions[i];
                (q.message.clone(), display(q, answers.get(&q.id).unwrap_or(&Value::Null)))
            })
            .collect();
        if let Some(p) = &problem {
            prompter.say(&format!("  ✗ {p}. Change that answer before saving."));
        }
        match prompter.review(&heading, &rows)? {
            Review::Save if problem.is_some() => {}
            Review::Save => break,
            Review::Stop => return Ok(Asked::Stopped(Value::Object(answers))),
            Review::Change(row) => {
                let i = *shown.get(row).ok_or_else(|| anyhow!("no answer {row} to change"))?;
                walk(prompter, stage, scope, &mut answers, Pass::Change(i))?;
            }
        }
    }

    let mut out = Map::new();
    for q in &stage.questions {
        let value = if scope.holds(q, None) { answers.get(&q.id).cloned() } else { None };
        out.insert(q.id.clone(), value.unwrap_or_else(|| q.empty_value()));
    }
    // What a stage records beside its questions (looked-up versions) stays.
    for (id, v) in answers {
        out.entry(id).or_insert(v);
    }
    Ok(Asked::Saved(Value::Object(out)))
}

/// What's wrong with a stage's answers taken together, which no single question can see: a use
/// case that includes or extends a title that doesn't exist, a story for a missing use case.
fn stage_problem(stage: &Stage, scope: &Scope) -> Option<String> {
    match stage.id.as_str() {
        "use-cases" | "user-stories" => {
            features::derive(&scope.root["use_cases"], &scope.root["user_stories"], &[]).err().map(|e| e.to_string())
        }
        _ => None,
    }
}

/// One pass through the questions. ← goes back to the question asked before this one in the pass.
fn walk(
    prompter: &mut dyn Prompter,
    stage: &Stage,
    scope: &mut Scope,
    answers: &mut Map<String, Value>,
    pass: Pass,
) -> Result<()> {
    let key = groundwork_domain::stage_key(&stage.id);
    let mut asked: Vec<usize> = Vec::new();
    let mut back_to: Option<usize> = None;
    let mut i = if let Pass::Change(k) = pass { k } else { 0 };
    while i < stage.questions.len() {
        let q = &stage.questions[i];
        if !scope.holds(q, None) {
            answers.insert(q.id.clone(), q.empty_value());
            scope.set(&key, &q.id, q.empty_value());
            i += 1;
            continue;
        }
        let answered = answers.get(&q.id).is_some_and(|v| !is_empty(v) || q.kind == QuestionKind::Confirm);
        let skip = back_to != Some(i)
            && answered
            && match pass {
                Pass::All => false,
                Pass::Missing => true,
                Pass::Change(k) => i != k,
            };
        if skip {
            i += 1;
            continue;
        }
        let going_back = back_to.take() == Some(i);
        let current = answers.get(&q.id).cloned();
        match ask(prompter, stage, q, scope, current.as_ref(), None, !asked.is_empty(), going_back)? {
            Step::Answer(v) => {
                answers.insert(q.id.clone(), v.clone());
                scope.set(&key, &q.id, v);
                asked.push(i);
                i += 1;
            }
            Step::Back => {
                if let Some(prev) = asked.pop() {
                    back_to = Some(prev);
                    i = prev;
                }
            }
        }
    }
    Ok(())
}

/// The options of a select or multiselect: its own, or built from earlier answers or the catalog.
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
        "roles" => root["idea"]["roles"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| r["role"].as_str())
            .map(|r| Choice { value: r.to_string(), label: r.to_string() })
            .collect(),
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

/// Suggested options, and the values that start checked.
fn suggestions(q: &Question, scope: &Scope) -> (Vec<Choice>, Vec<String>) {
    let Some(source) = &q.suggest else { return (vec![], vec![]) };
    if source == "actions" {
        // What each role does, split into actions: "finds the info, books a service" → two.
        let mut unique: Vec<String> = Vec::new();
        let lines = scope.root["idea"]["roles"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| r["does"].as_str())
            .flat_map(|d| d.split([',', ';']))
            .map(|s| s.trim().trim_end_matches('.').to_string())
            .filter(|s| !s.is_empty());
        for l in lines {
            if !unique.iter().any(|u| u.eq_ignore_ascii_case(&l)) {
                unique.push(l);
            }
        }
        let choices = unique.iter().map(|l| Choice { value: l.clone(), label: l.clone() }).collect();
        return (choices, unique);
    }
    if source == "use_case_titles" {
        // The use cases of the feature being asked, so far: nothing starts checked.
        let titles: Vec<Choice> = scope.root["use_cases"]["use_cases"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|u| u["title"].as_str())
            .filter(|t| !t.is_empty())
            .map(|t| Choice { value: t.to_string(), label: t.to_string() })
            .collect();
        return (titles, vec![]);
    }
    let Some(list) = scope.catalog.suggestions.get(source) else { return (vec![], vec![]) };
    let text: String = ["scope", "idea", "research", "use_cases"].iter().map(|k| words(&scope.root[*k])).collect();
    let ranked = rank(list, &text, &scope.root);
    let checked = ranked.iter().filter(|r| r.score >= CHECKED_FROM).map(|r| r.name.clone()).collect();
    let choices = ranked
        .iter()
        .take(10)
        .map(|r| {
            let why = if r.why.is_empty() { String::new() } else { format!(": {}", r.why) };
            Choice { value: r.name.clone(), label: format!("{}{why}  ({:.0}% match)", r.name, r.score * 100.0) }
        })
        .collect();
    (choices, checked)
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

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default()
}

/// Asks one question. `current` is its answer so far; `from_end` puts a group on its last item,
/// when you came back to it.
#[allow(clippy::too_many_arguments)]
fn ask(
    prompter: &mut dyn Prompter,
    stage: &Stage,
    q: &Question,
    scope: &mut Scope,
    current: Option<&Value>,
    group_item: Option<&Map<String, Value>>,
    can_go_back: bool,
    from_end: bool,
) -> Result<Step<Value>> {
    let mut current = current.cloned();
    loop {
        let step = match q.kind {
            QuestionKind::Select => {
                let mut options = choices(q, scope)?;
                if options.is_empty() {
                    prompter.say(&format!("Nothing fits \"{}\" yet: skipped.", q.message));
                    return Ok(Step::Answer(json!("")));
                }
                if !q.required {
                    options.push(Choice { value: String::new(), label: "None".into() });
                }
                let wanted = current
                    .as_ref()
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .or_else(|| q.recommend.as_deref().and_then(|rule| recommend(rule, &scope.root, &options)));
                let start =
                    wanted.and_then(|w| options.iter().position(|o| o.value == w)).or(q.recommended_index(&options));
                prompter.select(q, &options, start, can_go_back)?.map(|v| json!(v))
            }
            QuestionKind::Multiselect | QuestionKind::List => {
                let (mut options, suggested) = suggestions(q, scope);
                if q.kind == QuestionKind::Multiselect && q.suggest.is_none() {
                    options = choices(q, scope)?;
                    if options.is_empty() && !q.extras {
                        return Ok(Step::Answer(json!([])));
                    }
                }
                let start: Vec<String> = match (&current, &q.default) {
                    (Some(given), _) => strings(given),
                    (None, Some(Value::Array(d))) => d.iter().filter_map(Value::as_str).map(str::to_string).collect(),
                    (None, _) => suggested,
                };
                let checked: Vec<usize> =
                    options.iter().enumerate().filter(|(_, o)| start.contains(&o.value)).map(|(i, _)| i).collect();
                let extras: Vec<String> =
                    start.iter().filter(|s| !options.iter().any(|o| &o.value == *s)).cloned().collect();
                let mut shown = q.clone();
                shown.extras = q.extras || q.kind == QuestionKind::List;
                let line = |l: &str| validate(stage, &shown, &json!([l])).err().map(|e| e.to_string());
                let all = |all: &[String]| validate(stage, &shown, &json!(all)).err().map(|e| e.to_string());
                prompter.checklist(&shown, &options, &checked, &extras, &line, &all, can_go_back)?.map(|v| json!(v))
            }
            QuestionKind::Confirm => {
                let fallback = q.default.as_ref().and_then(Value::as_bool).unwrap_or(false);
                let recommended = q
                    .recommend
                    .as_deref()
                    .and_then(|rule| recommend(rule, &scope.root, &[]))
                    .and_then(|v| v.parse::<bool>().ok());
                let start = current.as_ref().and_then(Value::as_bool).or(recommended).unwrap_or(fallback);
                prompter.yes_no(q, start, can_go_back)?.map(|v| json!(v))
            }
            QuestionKind::Text | QuestionKind::Number => {
                let initial = match current.as_ref().and_then(Value::as_str) {
                    Some(s) if !s.is_empty() => Some(s.to_string()),
                    _ => default_text(q, scope, group_item),
                };
                let check = |input: &str| validate(stage, q, &json!(input.trim())).err().map(|e| e.to_string());
                prompter.text(q, initial.as_deref(), &check, can_go_back)?.map(|v| json!(v.trim()))
            }
            QuestionKind::Group => ask_group(prompter, stage, q, scope, current.as_ref(), can_go_back, from_end)?,
        };
        let Step::Answer(value) = step else { return Ok(Step::Back) };
        match validate(stage, q, &value) {
            Ok(()) => return Ok(Step::Answer(value)),
            Err(e) => {
                prompter.say(&format!("  {e}"));
                current = Some(value);
            }
        }
    }
}

/// Where a group is: on a field of an item, or on "add another?" after an item.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pos {
    Field(usize, usize),
    More(usize),
}

/// A group, item by item. ← on an item's first field goes back to "add another?" before it, so an
/// item started by mistake is dropped by answering No there.
#[allow(clippy::too_many_arguments)]
fn ask_group(
    prompter: &mut dyn Prompter,
    stage: &Stage,
    q: &Question,
    scope: &mut Scope,
    current: Option<&Value>,
    can_go_back: bool,
    from_end: bool,
) -> Result<Step<Value>> {
    let label = q.item_label.clone().unwrap_or_else(|| "item".into());
    let key = groundwork_domain::stage_key(&stage.id);
    let mut items: Vec<Map<String, Value>> = match current {
        Some(Value::Array(a)) => a.iter().filter_map(|v| v.as_object().cloned()).collect(),
        Some(Value::Object(o)) => vec![o.clone()],
        _ => vec![],
    };
    let had_items = !items.is_empty();
    if items.is_empty() {
        items.push(Map::new());
    }
    // The next field of item `j` that applies, after field `after`.
    let next_field = |items: &[Map<String, Value>], scope: &Scope, j: usize, after: Option<usize>| {
        let start = after.map_or(0, |f| f + 1);
        (start..q.fields.len()).find(|&f| scope.holds(&q.fields[f], items.get(j)))
    };
    let mut pos = match (from_end && had_items, q.repeat) {
        (true, true) => Pos::More(items.len() - 1),
        (true, false) => {
            let f = (0..q.fields.len()).rev().find(|&f| scope.holds(&q.fields[f], items.first())).unwrap_or(0);
            Pos::Field(0, f)
        }
        _ => Pos::Field(0, next_field(&items, scope, 0, None).unwrap_or(0)),
    };
    let mut asked: Vec<Pos> = Vec::new();
    let mut back_to: Option<Pos> = None;
    loop {
        let going_back = back_to.take() == Some(pos);
        match pos {
            Pos::Field(j, f) => {
                let field = &q.fields[f];
                if q.repeat && next_field(&items, scope, j, None) == Some(f) {
                    prompter.say(&format!("{} · {label} {}", q.message, j + 1));
                }
                let value = items[j].get(&field.id).cloned();
                let item = items[j].clone();
                let back_allowed = !asked.is_empty() || can_go_back;
                match ask(prompter, stage, field, scope, value.as_ref(), Some(&item), back_allowed, going_back)? {
                    Step::Answer(v) => {
                        let taken = field.unique
                            && items.iter().enumerate().any(|(k, other)| k != j && other.get(&field.id) == Some(&v));
                        if taken {
                            prompter.say(&format!("  {v} is already used by another {label}: choose another."));
                            continue;
                        }
                        items[j].insert(field.id.clone(), v);
                        if q.repeat {
                            scope.set(&key, &q.id, Value::Array(items.iter().cloned().map(Value::Object).collect()));
                        }
                        asked.push(pos);
                        let next = next_field(&items, scope, j, Some(f));
                        // The fields a condition leaves out are empty.
                        for s in &q.fields[f + 1..next.unwrap_or(q.fields.len())] {
                            items[j].insert(s.id.clone(), s.empty_value());
                        }
                        pos = match (next, q.repeat) {
                            (Some(n), _) => Pos::Field(j, n),
                            (None, true) => Pos::More(j),
                            (None, false) => break,
                        };
                    }
                    Step::Back => match asked.pop() {
                        Some(p) => {
                            back_to = Some(p);
                            pos = p;
                        }
                        None => return Ok(Step::Back),
                    },
                }
            }
            Pos::More(j) => {
                let more = Question {
                    id: "more".into(),
                    kind: QuestionKind::Confirm,
                    message: format!("Add another {label}?"),
                    explain: Some(format!(
                        "Yes starts {label} {}. No finishes the list and drops any {label} after this one. \
                         ← goes back to the last answer.",
                        j + 2
                    )),
                    ..Default::default()
                };
                match prompter.yes_no(&more, j + 1 < items.len(), true)? {
                    Step::Answer(true) => {
                        if j + 1 == items.len() {
                            items.push(Map::new());
                        }
                        asked.push(pos);
                        pos = Pos::Field(j + 1, next_field(&items, scope, j + 1, None).unwrap_or(0));
                    }
                    Step::Answer(false) => {
                        items.truncate(j + 1);
                        break;
                    }
                    Step::Back => match asked.pop() {
                        Some(p) => {
                            back_to = Some(p);
                            pos = p;
                        }
                        None => return Ok(Step::Back),
                    },
                }
            }
        }
    }
    let values: Vec<Value> = items.into_iter().map(Value::Object).collect();
    if q.repeat {
        scope.set(&key, &q.id, Value::Array(values.clone()));
        Ok(Step::Answer(Value::Array(values)))
    } else {
        Ok(Step::Answer(values.into_iter().next().unwrap_or(json!({}))))
    }
}

/// An answer as one short line, for the review.
fn display(q: &Question, value: &Value) -> String {
    let label =
        |v: &str| q.options.iter().find(|o| o.value == v).map(|o| o.label.clone()).unwrap_or_else(|| v.to_string());
    let text = match (q.kind, value) {
        (QuestionKind::Confirm, Value::Bool(b)) => if *b { "Yes" } else { "No" }.to_string(),
        (QuestionKind::Select, Value::String(s)) if s.is_empty() => "none".into(),
        (QuestionKind::Select, Value::String(s)) => label(s),
        (_, Value::String(s)) if s.is_empty() => "(empty)".into(),
        (_, Value::String(s)) => s.clone(),
        (QuestionKind::Group, Value::Array(items)) => {
            let first = q.fields.first().map(|f| f.id.as_str()).unwrap_or("");
            let names: Vec<&str> = items.iter().filter_map(|i| i.get(first).and_then(Value::as_str)).collect();
            format!("{} {}: {}", items.len(), q.item_label.as_deref().unwrap_or("items"), names.join(", "))
        }
        (_, Value::Array(items)) if items.is_empty() => "(none)".into(),
        (_, Value::Array(items)) => items.iter().filter_map(Value::as_str).map(label).collect::<Vec<_>>().join("; "),
        (_, Value::Null) => "(not answered)".into(),
        (_, other) => other.to_string(),
    };
    if text.chars().count() > 90 { format!("{}…", text.chars().take(89).collect::<String>()) } else { text }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, VecDeque};

    use groundwork_contracts::Check;
    use groundwork_domain::catalog::Foundation;

    use super::*;

    /// What the scripted terminal answers, in order.
    enum Reply {
        Text(&'static str),
        Pick(&'static str),
        Yes(bool),
        Back,
        Choose(Review),
    }

    /// A terminal that answers from a script, and notes what each question started with.
    struct Scripted {
        replies: VecDeque<Reply>,
        seen: Vec<String>,
    }

    impl Scripted {
        fn new(replies: Vec<Reply>) -> Scripted {
            Scripted { replies: replies.into(), seen: vec![] }
        }
        fn next(&mut self, what: String) -> Reply {
            self.seen.push(what.clone());
            self.replies.pop_front().unwrap_or_else(|| panic!("no reply left for {what}"))
        }
    }

    impl Prompter for Scripted {
        fn select(
            &mut self,
            q: &Question,
            choices: &[Choice],
            current: Option<usize>,
            _: bool,
        ) -> Result<Step<String>> {
            let on = current.map(|i| choices[i].value.clone()).unwrap_or_default();
            Ok(match self.next(format!("{}={on}", q.id)) {
                Reply::Pick(v) => Step::Answer(v.into()),
                Reply::Back => Step::Back,
                _ => panic!("{} wants a pick", q.id),
            })
        }
        fn checklist(
            &mut self,
            q: &Question,
            _: &[Choice],
            _: &[usize],
            _: &[String],
            _: Check<str>,
            _: Check<[String]>,
            _: bool,
        ) -> Result<Step<Vec<String>>> {
            panic!("{} isn't scripted", q.id)
        }
        fn text(&mut self, q: &Question, initial: Option<&str>, check: Check<str>, _: bool) -> Result<Step<String>> {
            Ok(match self.next(format!("{}={}", q.id, initial.unwrap_or(""))) {
                Reply::Text(t) => {
                    assert_eq!(check(t), None, "{t}");
                    Step::Answer(t.into())
                }
                Reply::Back => Step::Back,
                _ => panic!("{} wants a text", q.id),
            })
        }
        fn yes_no(&mut self, q: &Question, current: bool, _: bool) -> Result<Step<bool>> {
            Ok(match self.next(format!("{}={current}", q.id)) {
                Reply::Yes(b) => Step::Answer(b),
                Reply::Back => Step::Back,
                _ => panic!("{} wants yes or no", q.id),
            })
        }
        fn confirm(&mut self, _: &str, default: bool) -> Result<bool> {
            Ok(default)
        }
        fn review(&mut self, _: &str, _: &[(String, String)]) -> Result<Review> {
            Ok(match self.next("review".into()) {
                Reply::Choose(r) => r,
                _ => panic!("the review wants a choice"),
            })
        }
        fn say(&mut self, _: &str) {}
    }

    fn catalog() -> Catalog {
        Catalog {
            stages: vec![],
            stacks: BTreeMap::new(),
            hosts: BTreeMap::new(),
            foundation: Foundation { recipe_order: vec![], tools: vec![] },
            suggestions: BTreeMap::new(),
            feature: None,
        }
    }

    fn stage(questions: Value) -> Stage {
        serde_json::from_value(json!({"id": "scope", "number": 0, "title": "Scope", "questions": questions})).unwrap()
    }

    fn run(stage: &Stage, previous: Option<Value>, replies: Vec<Reply>) -> (Asked, Vec<String>) {
        let catalog = catalog();
        let mut scope = Scope::new(&catalog, &Map::new());
        let mut p = Scripted::new(replies);
        let asked = ask_stage(&mut p, stage, &mut scope, previous.as_ref()).unwrap();
        assert!(p.replies.is_empty(), "replies left over");
        (asked, p.seen)
    }

    #[test]
    fn back_returns_to_the_last_answer_with_it_filled_in() {
        let s = stage(json!([
            {"id": "owner", "type": "text", "message": "?"},
            {"id": "has_deadline", "type": "confirm", "message": "?"},
            {"id": "deadline", "type": "text", "message": "?", "format": "date",
             "when": {"answer": "scope.has_deadline", "equals": true}}
        ]));
        use Reply::*;
        let (asked, seen) =
            run(&s, None, vec![Text("me"), Back, Text("Lua"), Yes(true), Text("2027-02-28"), Choose(Review::Save)]);
        assert_eq!(seen[..3], ["owner=", "has_deadline=false", "owner=me"]);
        assert_eq!(asked, Asked::Saved(json!({"owner": "Lua", "has_deadline": true, "deadline": "2027-02-28"})));
    }

    #[test]
    fn an_item_started_by_mistake_is_dropped_by_going_back() {
        let s = stage(json!([{"id": "roles", "type": "group", "message": "?", "repeat": true, "item_label": "role",
            "fields": [{"id": "role", "type": "text", "message": "?"}]}]));
        use Reply::*;
        // Yes to "add another", then ← on the new role's first field, then No.
        let (asked, seen) = run(&s, None, vec![Text("Customer"), Yes(true), Back, Yes(false), Choose(Review::Save)]);
        assert_eq!(seen[2..4], ["role=".to_string(), "more=true".to_string()]);
        assert_eq!(asked, Asked::Saved(json!({"roles": [{"role": "Customer"}]})));
    }

    #[test]
    fn the_review_changes_one_answer_and_asks_what_it_brings_in() {
        let s = stage(json!([
            {"id": "owner", "type": "text", "message": "?"},
            {"id": "has_deadline", "type": "confirm", "message": "?"},
            {"id": "deadline", "type": "text", "message": "?", "format": "date",
             "when": {"answer": "scope.has_deadline", "equals": true}}
        ]));
        use Reply::*;
        let previous = json!({"owner": "me", "has_deadline": false, "deadline": ""});
        let replies = vec![Choose(Review::Change(1)), Yes(true), Text("2027-02-28"), Choose(Review::Save)];
        let (asked, seen) = run(&s, Some(previous), replies);
        assert_eq!(seen, ["review", "has_deadline=false", "deadline=", "review"]);
        assert_eq!(asked, Asked::Saved(json!({"owner": "me", "has_deadline": true, "deadline": "2027-02-28"})));
    }

    #[test]
    fn stopping_at_the_review_keeps_a_draft() {
        let s = stage(json!([{"id": "kind", "type": "select", "message": "?",
            "options": [{"value": "frontend", "label": "Frontend"}, {"value": "fullstack", "label": "Full stack"}]}]));
        use Reply::*;
        let (asked, _) = run(&s, None, vec![Pick("fullstack"), Choose(Review::Stop)]);
        assert_eq!(asked, Asked::Stopped(json!({"kind": "fullstack"})));
    }
}
