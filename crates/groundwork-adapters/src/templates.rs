//! Templates with minijinja: Jinja syntax, blocks trimmed, undefined names an error.

use anyhow::{Result, anyhow};
use groundwork_contracts::Templates;
use groundwork_domain::labels::Labels;
use groundwork_domain::text::{article, slug, url_encode};
use minijinja::syntax::SyntaxConfig;
use minijinja::value::Serde;
use minijinja::{Environment, UndefinedBehavior};
use serde_json::Value;

pub struct Minijinja;

impl Templates for Minijinja {
    fn render(&self, name: &str, source: &str, ctx: &Value, labels: &Labels) -> Result<String> {
        let mut env = Environment::new();
        env.set_undefined_behavior(UndefinedBehavior::Strict);
        let syntax = SyntaxConfig::builder()
            .trim_blocks(true)
            .lstrip_blocks(true)
            .keep_trailing_newline(true)
            .build()
            .map_err(|e| anyhow!("{e:#}"))?;
        env.set_syntax(syntax);

        let labels = labels.clone();
        env.add_filter("label", move |value: minijinja::Value, table: String| -> String {
            let json = serde_json::to_value(&value).unwrap_or(Value::Null);
            labels.label(&json, &table)
        });
        env.add_filter("article", |text: String| -> String { article(&text) });
        env.add_filter("slug", |text: String| -> String { slug(&text) });
        env.add_filter("urlencode", |text: String| -> String { url_encode(&text) });

        env.add_template_owned(name.to_string(), source.to_string()).map_err(|e| anyhow!("{name}: {e:#}"))?;
        let template = env.get_template(name).map_err(|e| anyhow!("{name}: {e:#}"))?;
        template.render(minijinja::Value::from(Serde(ctx))).map_err(|e| anyhow!("{name}: {e:#}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn render(source: &str, ctx: Value) -> Result<String> {
        Minijinja.render("t", source, &ctx, &Labels::default())
    }

    #[test]
    fn blocks_are_trimmed_and_the_last_newline_kept() {
        let out = render("{% for x in xs %}\n- {{ x }}\n{% endfor %}\n", json!({"xs": [1, 2]})).unwrap();
        assert_eq!(out, "- 1\n- 2\n");
    }

    #[test]
    fn undefined_names_are_errors() {
        assert!(render("{{ nothing }}", json!({})).is_err());
    }

    #[test]
    fn the_filters_work() {
        assert_eq!(render("{{ 'engineer' | article }}", json!({})).unwrap(), "an engineer");
        assert_eq!(render("{{ 'Asset details' | slug }}", json!({})).unwrap(), "asset-details");
        assert_eq!(render("{{ x | label('t') }}", json!({"x": "a"})).unwrap(), "a");
        assert_eq!(render("{{ 'a b' | urlencode }}", json!({})).unwrap(), "a%20b");
    }
}
