//! Answers: one object per stage, keyed like the template context (`use_cases`, `mvp_pages`).

use serde_json::{Map, Value};

use crate::stage::{Format, Question, QuestionKind, Stage};
use crate::text::{is_date, verb_problem};
use crate::{DomainError, stage_key};

pub type Answers = Map<String, Value>;

/// Follow a dotted path (`options.platform`, `mvp_pages.pages`) through a value.
pub fn lookup<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(root, |v, part| v.get(part))
}

/// A stage's answers with every question present: unasked ones get their empty value.
pub fn complete(stage: &Stage, given: Option<&Value>) -> Value {
    let mut out = Map::new();
    if let Some(Value::Object(given)) = given {
        out.extend(given.clone());
    }
    for q in &stage.questions {
        let value = out.entry(q.id.clone()).or_insert_with(|| q.empty_value());
        fill(q, value);
    }
    Value::Object(out)
}

/// Inside a group, every field present too, at any depth.
fn fill(q: &Question, value: &mut Value) {
    if q.kind != QuestionKind::Group {
        return;
    }
    let items: Vec<&mut Value> = match value {
        Value::Array(items) => items.iter_mut().collect(),
        item @ Value::Object(_) => vec![item],
        _ => return,
    };
    for item in items {
        if let Value::Object(map) = item {
            for field in &q.fields {
                let v = map.entry(field.id.clone()).or_insert_with(|| field.empty_value());
                fill(field, v);
            }
        }
    }
}

/// Checks a given answer against its question: the type, the options, the pattern, the length.
pub fn validate(stage: &Stage, q: &Question, value: &Value) -> Result<(), DomainError> {
    let fail =
        |problem: String| DomainError::InvalidAnswer { stage: stage_key(&stage.id), question: q.id.clone(), problem };
    match (q.kind, value) {
        (_, Value::Null) if !q.required => Ok(()),
        (QuestionKind::Text | QuestionKind::Number, Value::String(s)) => {
            if s.trim().is_empty() {
                return if q.required { Err(fail("an answer is required".into())) } else { Ok(()) };
            }
            if let Some(pattern) = &q.pattern {
                let re = regex_lite::Regex::new(pattern).map_err(|e| fail(format!("bad pattern: {e}")))?;
                if !re.is_match(s) {
                    return Err(fail(format!("\"{s}\" doesn't match {pattern}")));
                }
            }
            line_problem(q, s.trim()).map_or(Ok(()), |p| Err(fail(p)))
        }
        (QuestionKind::Number, Value::Number(_)) => Ok(()),
        (QuestionKind::Select, Value::String(s)) => {
            if s.is_empty() && !q.required {
                return Ok(());
            }
            if !q.options.is_empty() && !q.options.iter().any(|o| &o.value == s) {
                return Err(fail(format!("\"{s}\" isn't one of the options")));
            }
            Ok(())
        }
        (QuestionKind::Confirm, Value::Bool(_)) => Ok(()),
        (QuestionKind::Multiselect, Value::Array(items)) => {
            for item in items {
                let s = item.as_str().ok_or_else(|| fail("each choice is a text".into()))?;
                let listed = q.options.iter().any(|o| o.value == s);
                if !q.options.is_empty() && !listed && !q.extras {
                    return Err(fail(format!("\"{s}\" isn't one of the options")));
                }
                if !listed && let Some(p) = line_problem(q, s) {
                    return Err(fail(p));
                }
            }
            if items.is_empty() && q.required {
                return Err(fail("choose at least one".into()));
            }
            Ok(())
        }
        (QuestionKind::List, Value::Array(items)) => {
            if items.iter().any(|i| !i.is_string()) {
                return Err(fail("each line is a text: quote lines that contain \": \"".into()));
            }
            if items.is_empty() && q.required {
                return Err(fail("at least one line is required".into()));
            }
            for line in items.iter().filter_map(Value::as_str) {
                if let Some(p) = line_problem(q, line) {
                    return Err(fail(p));
                }
            }
            Ok(())
        }
        (QuestionKind::Group, Value::Array(items)) if q.repeat => {
            for item in items {
                validate_group_item(stage, q, item)?;
            }
            if q.required && items.is_empty() {
                return Err(fail("at least one is required".into()));
            }
            for field in q.fields.iter().filter(|f| f.unique) {
                let mut seen = Vec::new();
                for item in items {
                    let v = item.get(&field.id).cloned().unwrap_or(Value::Null);
                    if seen.contains(&v) {
                        return Err(fail(format!("{} {v} is used twice", field.id)));
                    }
                    seen.push(v);
                }
            }
            Ok(())
        }
        (QuestionKind::Group, item @ Value::Object(_)) => validate_group_item(stage, q, item),
        (kind, other) => Err(fail(format!("expected a {kind:?} answer, got {other}"))),
    }
}

/// A typed line's problem: too long, not a date, or not starting with a verb.
fn line_problem(q: &Question, line: &str) -> Option<String> {
    if let Some(max) = q.max_length
        && line.chars().count() > max
    {
        return Some(format!("keep it short: at most {max} characters, this is {}", line.chars().count()));
    }
    match q.format {
        Some(Format::Date) if !is_date(line) => {
            Some(format!("\"{line}\" isn't a date: write it as YYYY-MM-DD, like 2027-02-28"))
        }
        Some(Format::Verbs) => verb_problem(line),
        _ => None,
    }
}

fn validate_group_item(stage: &Stage, group: &Question, item: &Value) -> Result<(), DomainError> {
    for field in &group.fields {
        let value = item.get(&field.id).cloned().unwrap_or_else(|| field.empty_value());
        // A field asked only under a condition may be empty: its condition didn't hold.
        if field.when.is_some() && is_empty(&value) {
            continue;
        }
        if field.required || !is_empty(&value) {
            validate(stage, field, &value)?;
        }
    }
    Ok(())
}

pub fn is_empty(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn stage(questions: Value) -> Stage {
        serde_json::from_value(json!({"id": "idea", "number": 1, "title": "Idea", "questions": questions})).unwrap()
    }

    #[test]
    fn lookup_follows_dots() {
        let v = json!({"options": {"platform": "web-app"}});
        assert_eq!(lookup(&v, "options.platform"), Some(&json!("web-app")));
        assert_eq!(lookup(&v, "options.nothing"), None);
    }

    #[test]
    fn completion_fills_unasked_questions() {
        let s = stage(
            json!([{"id": "name", "type": "text", "message": "?"}, {"id": "roles", "type": "list", "message": "?"}]),
        );
        let done = complete(&s, Some(&json!({"name": "Twinora"})));
        assert_eq!(done, json!({"name": "Twinora", "roles": []}));
    }

    #[test]
    fn completion_fills_fields_inside_groups() {
        let s = stage(json!([{"id": "pages", "type": "group", "message": "?", "repeat": true, "fields": [
            {"id": "name", "type": "text", "message": "?"},
            {"id": "elements", "type": "group", "message": "?", "repeat": true, "required": false, "fields": []}
        ]}]));
        let done = complete(&s, Some(&json!({"pages": [{"name": "Areas"}]})));
        assert_eq!(done, json!({"pages": [{"name": "Areas", "elements": []}]}));
    }

    #[test]
    fn validation_catches_bad_answers() {
        let s = stage(json!([
            {"id": "slug", "type": "text", "message": "?", "pattern": "^[a-z][a-z0-9-]*$"},
            {"id": "patterns", "type": "list", "message": "?", "required": false}
        ]));
        assert!(validate(&s, &s.questions[0], &json!("twinora")).is_ok());
        assert!(validate(&s, &s.questions[0], &json!("Twinora")).is_err());
        // An unquoted "Contracts first: …" in YAML is a map, not a line.
        assert!(validate(&s, &s.questions[1], &json!([{"Contracts first": "OpenAPI"}])).is_err());
        assert!(validate(&s, &s.questions[1], &json!([])).is_ok());
    }

    #[test]
    fn formats_and_lengths_are_checked() {
        let s = stage(json!([
            {"id": "deadline", "type": "text", "message": "?", "format": "date"},
            {"id": "actions", "type": "list", "message": "?", "format": "verbs", "max_length": 40},
            {"id": "patterns", "type": "multiselect", "message": "?", "extras": true,
             "options": [{"value": "pwa", "label": "PWA"}]}
        ]));
        assert!(validate(&s, &s.questions[0], &json!("2027-02-28")).is_ok());
        assert!(validate(&s, &s.questions[0], &json!("no")).is_err());
        assert!(validate(&s, &s.questions[1], &json!(["books a service"])).is_ok());
        assert!(validate(&s, &s.questions[1], &json!(["the booking"])).is_err());
        assert!(validate(&s, &s.questions[1], &json!(["books a service and then a very long tail of words"])).is_err());
        assert!(validate(&s, &s.questions[2], &json!(["pwa", "Static site"])).is_ok());
    }

    #[test]
    fn unique_fields_must_differ() {
        let s = stage(json!([{"id": "features", "type": "group", "message": "?", "repeat": true, "fields": [
            {"id": "prefix", "type": "text", "message": "?", "unique": true}
        ]}]));
        let twice = json!([{"prefix": "A"}, {"prefix": "A"}]);
        assert!(validate(&s, &s.questions[0], &twice).is_err());
    }
}
