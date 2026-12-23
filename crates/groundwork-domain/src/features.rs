//! Features as the documents see them: numbered use cases with their diagram nodes, and their stories.
//!
//! UC-A3, US-A3 and slice A3 share the feature's prefix. Use cases and stories are numbered in the
//! order they were given, per feature.

use serde_json::{Value, json};

use crate::DomainError;
use crate::text::{initials, slug};

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn texts(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

/// Builds the `features` list from the use-case and story answers, and the MVP's story ids.
pub fn derive(use_cases: &Value, stories: &Value, mvp: &[String]) -> Result<Vec<Value>, DomainError> {
    let mut features: Vec<Value> = Vec::new();
    let mut prefixes: Vec<String> = Vec::new();
    let empty = vec![];
    for f in use_cases.get("features").and_then(Value::as_array).unwrap_or(&empty) {
        let name = text(f, "name");
        let prefix = text(f, "prefix").to_string();
        if prefixes.contains(&prefix) {
            return Err(DomainError::DuplicatePrefix(prefix));
        }
        prefixes.push(prefix.clone());
        let feature_slug = match text(f, "slug") {
            "" => slug(name),
            s => s.to_string(),
        };

        let mut actors: Vec<(String, String)> = Vec::new(); // (name, node id)
        let mut ucs: Vec<Value> = Vec::new();
        for (n, u) in f.get("use_cases").and_then(Value::as_array).unwrap_or(&empty).iter().enumerate() {
            let n = n + 1;
            let actor = text(u, "actor").to_string();
            let actor_node = match actors.iter().find(|(a, _)| *a == actor) {
                Some((_, id)) => id.clone(),
                None => {
                    let base = initials(&actor);
                    let mut id = base.clone();
                    let mut i = 2;
                    while actors.iter().any(|(_, a)| *a == id) || is_use_case_node(&id) {
                        id = format!("{base}{i}");
                        i += 1;
                    }
                    actors.push((actor.clone(), id.clone()));
                    id
                }
            };
            let mut uc = u.clone();
            let obj = uc.as_object_mut().expect("a use case is an object");
            obj.insert("id".into(), json!(format!("UC-{prefix}{n}")));
            obj.insert("node".into(), json!(format!("UC{n}")));
            obj.insert("actor_node".into(), json!(actor_node));
            for key in ["main_flow", "alternatives", "includes", "extends"] {
                obj.entry(key).or_insert_with(|| json!([]));
            }
            obj.entry("precondition").or_insert_with(|| json!(""));
            ucs.push(uc);
        }

        let nodes: Vec<(String, String, String)> = ucs
            .iter()
            .map(|u| (text(u, "title").to_string(), text(u, "node").to_string(), text(u, "id").to_string()))
            .collect();
        for uc in &mut ucs {
            for (relation, key) in [("includes", "include_nodes"), ("extends", "extend_nodes")] {
                let mut resolved = Vec::new();
                for title in texts(uc, relation) {
                    let node =
                        nodes.iter().find(|(t, _, _)| *t == title).ok_or_else(|| DomainError::UnknownUseCase {
                            use_case: text(uc, "id").to_string(),
                            relation: relation.to_string(),
                            title: title.clone(),
                            feature: name.to_string(),
                        })?;
                    resolved.push(json!(node.1));
                }
                uc.as_object_mut().expect("object").insert(key.into(), Value::Array(resolved));
            }
        }

        features.push(json!({
            "name": name,
            "slug": feature_slug,
            "prefix": prefix,
            "use_cases": ucs,
            "actors": actors.iter().map(|(a, id)| json!({"id": id, "name": a})).collect::<Vec<_>>(),
            "stories": [],
            // Set when the feature was added to an existing project: its own complexity, size and tools.
            "scope": f.get("scope").cloned().unwrap_or(Value::Null),
        }));
    }

    for s in stories.get("stories").and_then(Value::as_array).unwrap_or(&empty) {
        let uc_id = text(s, "use_case");
        let feature = features
            .iter_mut()
            .find(|f| f["use_cases"].as_array().is_some_and(|ucs| ucs.iter().any(|u| text(u, "id") == uc_id)))
            .ok_or_else(|| DomainError::StoryWithoutUseCase {
                story: text(s, "title").into(),
                use_case: uc_id.into(),
            })?;
        let prefix = text(feature, "prefix").to_string();
        let list = feature["stories"].as_array_mut().expect("stories is a list");
        let id = format!("US-{prefix}{}", list.len() + 1);
        let mut story = s.clone();
        let obj = story.as_object_mut().expect("a story is an object");
        obj.insert("mvp".into(), json!(mvp.contains(&id)));
        obj.insert("id".into(), json!(id));
        obj.entry("criteria").or_insert_with(|| json!([]));
        list.push(story);
    }
    Ok(features)
}

fn is_use_case_node(id: &str) -> bool {
    id.strip_prefix("UC").is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
}

/// The choices for a story's "which use case" question: every use case so far, as `UC-A1 Browse areas`.
pub fn use_case_choices(features: &[Value]) -> Vec<(String, String)> {
    features
        .iter()
        .flat_map(|f| f["use_cases"].as_array().cloned().unwrap_or_default())
        .map(|u| (text(&u, "id").to_string(), format!("{} {}", text(&u, "id"), text(&u, "title"))))
        .collect()
}

/// The choices for the MVP question: every story, as `US-A1 See all areas of my facility`.
pub fn story_choices(features: &[Value]) -> Vec<(String, String)> {
    features
        .iter()
        .flat_map(|f| f["stories"].as_array().cloned().unwrap_or_default())
        .map(|s| {
            (text(&s, "id").to_string(), format!("{} {} ({})", text(&s, "id"), text(&s, "title"), text(&s, "priority")))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn areas() -> Value {
        json!({"features": [{"name": "Areas", "prefix": "A", "use_cases": [
            {"title": "Browse areas", "actor": "Engineer"},
            {"title": "Search areas", "actor": "Engineer", "extends": ["Browse areas"]},
            {"title": "Process capture", "actor": "Processing worker"}
        ]}]})
    }

    #[test]
    fn use_cases_are_numbered_with_the_prefix() {
        let f = derive(&areas(), &json!({}), &[]).unwrap();
        let ucs = f[0]["use_cases"].as_array().unwrap();
        assert_eq!(ucs[1]["id"], "UC-A2");
        assert_eq!(ucs[1]["extend_nodes"], json!(["UC1"]));
        assert_eq!(f[0]["slug"], "areas");
        assert_eq!(f[0]["actors"], json!([{"id": "E", "name": "Engineer"}, {"id": "PW", "name": "Processing worker"}]));
    }

    #[test]
    fn stories_join_their_feature() {
        let stories = json!({"stories": [{"use_case": "UC-A2", "title": "Find an area", "priority": "M"}]});
        let f = derive(&areas(), &stories, &["US-A1".to_string()]).unwrap();
        assert_eq!(f[0]["stories"][0]["id"], "US-A1");
        assert_eq!(f[0]["stories"][0]["mvp"], true);
    }

    #[test]
    fn unknown_titles_and_use_cases_are_errors() {
        let bad = json!({"features": [{"name": "Areas", "prefix": "A", "use_cases": [
            {"title": "Search", "actor": "Engineer", "extends": ["Browse"]}]}]});
        assert!(matches!(derive(&bad, &json!({}), &[]), Err(DomainError::UnknownUseCase { .. })));
        let orphan = json!({"stories": [{"use_case": "UC-B1", "title": "x"}]});
        assert!(matches!(derive(&areas(), &orphan, &[]), Err(DomainError::StoryWithoutUseCase { .. })));
    }

    #[test]
    fn actor_ids_never_clash_with_use_case_nodes() {
        assert!(is_use_case_node("UC12"));
        assert!(!is_use_case_node("UC"));
        assert!(!is_use_case_node("E"));
    }
}
