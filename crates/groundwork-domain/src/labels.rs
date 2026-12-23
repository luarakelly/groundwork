//! The labels behind answer values, for the documents: `new-product` → "A new product".

use std::collections::BTreeMap;

use serde_json::Value;

use crate::catalog::Catalog;
use crate::stage::Question;
use crate::stage_key;

/// `scope.kind` → (`new-product` → "A new product"); also `stacks` and `hosts`.
#[derive(Debug, Clone, Default)]
pub struct Labels(pub BTreeMap<String, BTreeMap<String, String>>);

impl Labels {
    pub fn from_catalog(catalog: &Catalog) -> Labels {
        let mut map = BTreeMap::new();
        for stage in catalog.stages.iter().chain(catalog.feature.as_ref()) {
            collect(&stage_key(&stage.id), &stage.questions, &mut map);
        }
        map.insert("stacks".into(), catalog.stacks.iter().map(|(id, s)| (id.clone(), s.label.clone())).collect());
        map.insert(
            "hosts".into(),
            catalog
                .hosts
                .iter()
                .map(|(id, h)| (id.clone(), h.get("label").and_then(Value::as_str).unwrap_or(id).to_string()))
                .collect(),
        );
        Labels(map)
    }

    /// The label of `value` in the table `table`, or the value itself. A list becomes "a, b".
    pub fn label(&self, value: &Value, table: &str) -> String {
        let one = |v: &str| self.0.get(table).and_then(|t| t.get(v)).cloned().unwrap_or_else(|| v.to_string());
        match value {
            Value::String(s) => one(s),
            Value::Array(items) => items.iter().filter_map(Value::as_str).map(one).collect::<Vec<_>>().join(", "),
            Value::Null => String::new(),
            other => other.to_string(),
        }
    }
}

fn collect(prefix: &str, questions: &[Question], map: &mut BTreeMap<String, BTreeMap<String, String>>) {
    for q in questions {
        if !q.options.is_empty() {
            map.insert(
                format!("{prefix}.{}", q.id),
                q.options.iter().map(|o| (o.value.clone(), o.label.clone())).collect(),
            );
        }
        collect(prefix, &q.fields, map);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn values_and_lists_get_their_labels() {
        let labels = Labels(BTreeMap::from([(
            "scope.risks".to_string(),
            BTreeMap::from([("irreversible".to_string(), "Decisions that can't be undone".to_string())]),
        )]));
        assert_eq!(labels.label(&json!("irreversible"), "scope.risks"), "Decisions that can't be undone");
        assert_eq!(
            labels.label(&json!(["irreversible", "other"]), "scope.risks"),
            "Decisions that can't be undone, other"
        );
        assert_eq!(labels.label(&json!("x"), "nowhere"), "x");
    }
}
