//! Suggestions from your answers: design patterns and research questions that probably fit.
//!
//! Each entry in `catalog/suggest/` lists keywords. Every keyword found in your answers is a piece
//! of evidence, and the pieces add up the way independent chances do (1 − (1 − a)(1 − b)…), so two
//! weak hints count for more than one, and nothing reaches 100%. The score is a match, not a fact:
//! you remove what doesn't fit and add what's missing.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::answers::lookup;
use crate::stage::Condition;

/// How much one keyword counts: a plain one, and one marked strong.
const PLAIN: f64 = 0.35;
const STRONG: f64 = 0.7;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Suggestion {
    pub name: String,
    /// One line on what it is, shown beside the option.
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Keywords that nearly decide it on their own.
    #[serde(default)]
    pub strong: Vec<String>,
    /// Offered only when an earlier answer allows it.
    #[serde(default)]
    pub when: Option<Condition>,
}

/// A suggestion with its score (0 to 1) and the keywords that matched.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranked {
    pub name: String,
    pub why: String,
    pub score: f64,
    pub matched: Vec<String>,
}

/// Whether `keyword` starts a word in `text` (both lowercase): `book` finds "booking" and "books",
/// but not "ebook".
fn finds(text: &str, keyword: &str) -> bool {
    text.match_indices(keyword)
        .any(|(i, _)| i == 0 || !text[..i].chars().next_back().is_some_and(char::is_alphanumeric))
}

/// The suggestions that match `text`, best first. `root` holds the answers their conditions read.
pub fn rank(list: &[Suggestion], text: &str, root: &Value) -> Vec<Ranked> {
    let text = text.to_lowercase();
    let mut out: Vec<Ranked> = list
        .iter()
        .filter(|s| s.when.as_ref().is_none_or(|c| c.holds_for(lookup(root, &c.answer).unwrap_or(&Value::Null))))
        .filter_map(|s| {
            let mut miss = 1.0;
            let mut matched = Vec::new();
            for (words, weight) in [(&s.strong, STRONG), (&s.keywords, PLAIN)] {
                for k in words {
                    if finds(&text, &k.to_lowercase()) {
                        miss *= 1.0 - weight;
                        matched.push(k.clone());
                    }
                }
            }
            (!matched.is_empty()).then(|| Ranked {
                name: s.name.clone(),
                why: s.why.clone(),
                score: 1.0 - miss,
                matched,
            })
        })
        .collect();
    out.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.name.cmp(&b.name)));
    out
}

/// Every text in a value, one per line: the words suggestions are matched against. What the
/// project won't do (`wont_do`) is left out: "no user accounts" is no reason to suggest sign-in.
pub fn words(value: &Value) -> String {
    let mut out = String::new();
    collect(value, &mut out);
    out
}

fn collect(value: &Value, out: &mut String) {
    match value {
        Value::String(s) => {
            out.push_str(s);
            out.push('\n');
        }
        Value::Array(items) => items.iter().for_each(|v| collect(v, out)),
        Value::Object(map) => map.iter().filter(|(k, _)| *k != "wont_do").for_each(|(_, v)| collect(v, out)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(name: &str, keywords: &[&str], strong: &[&str]) -> Suggestion {
        Suggestion {
            name: name.into(),
            why: String::new(),
            keywords: keywords.iter().map(|k| k.to_string()).collect(),
            strong: strong.iter().map(|k| k.to_string()).collect(),
            when: None,
        }
    }

    #[test]
    fn more_evidence_ranks_higher() {
        let list = [entry("PWA", &["install", "offline"], &[]), entry("Booking", &["calendar"], &["book"])];
        let ranked = rank(&list, "Customers book a time and install the app, even offline", &json!({}));
        assert_eq!(ranked[0].name, "Booking");
        assert!((ranked[0].score - 0.7).abs() < 1e-9);
        assert!((ranked[1].score - (1.0 - 0.65 * 0.65)).abs() < 1e-9);
    }

    #[test]
    fn keywords_start_words_and_conditions_filter() {
        assert!(finds("online booking", "book"));
        assert!(!finds("an ebook", "book"));
        let mut gated = entry("Auth", &["login"], &[]);
        gated.when =
            Some(Condition { answer: "scope.users".into(), contains: Some(json!("signed-in")), ..Default::default() });
        assert!(rank(&[gated.clone()], "login", &json!({"scope": {"users": ["visitors"]}})).is_empty());
        assert_eq!(rank(&[gated], "login", &json!({"scope": {"users": ["signed-in"]}})).len(), 1);
    }

    #[test]
    fn words_gathers_every_text() {
        assert_eq!(words(&json!({"a": "x", "b": ["y", {"c": "z"}], "d": 1})), "x\ny\nz\n");
        assert_eq!(words(&json!({"problem": "booking", "wont_do": ["no accounts"]})), "booking\n");
    }
}
