//! YAML with serde-saphyr (serde_yaml is deprecated, and its fork serde_yml unmaintained).

use anyhow::{Result, anyhow};
use groundwork_contracts::Yaml;
use serde_json::Value;

pub struct Saphyr;

impl Yaml for Saphyr {
    fn parse(&self, name: &str, text: &str) -> Result<Value> {
        let value: Value = serde_saphyr::from_str(text).map_err(|e| anyhow!("{name}: {e}"))?;
        Ok(value)
    }

    fn write(&self, value: &Value) -> Result<String> {
        serde_saphyr::to_string(value).map_err(|e| anyhow!("writing YAML: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn yaml_round_trips() {
        let v = json!({"answers": {"idea": {"name": "Twinora", "roles": ["a: b"]}}, "files": {"justfile": "ab12"}});
        let text = Saphyr.write(&v).unwrap();
        assert_eq!(Saphyr.parse("t", &text).unwrap(), v);
    }

    #[test]
    fn quoted_versions_stay_text() {
        let v = Saphyr.parse("t", "version: \"2.18\"\nn: 3\n").unwrap();
        assert_eq!(v, json!({"version": "2.18", "n": 3}));
    }
}
