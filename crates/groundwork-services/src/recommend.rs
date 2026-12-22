//! Recommendations from earlier answers: the option a question starts on, which you can change.

use groundwork_domain::stage::Choice;
use serde_json::Value;

/// The recommended value for `rule`, if the answers so far point to one. For a yes/no question it's
/// `"true"` or `"false"`.
pub fn recommend(rule: &str, root: &Value, choices: &[Choice]) -> Option<String> {
    let scope = &root["scope"];
    let yes = |id: &str| scope[id].as_bool().unwrap_or(false);
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    match rule {
        // SQLite until many writers or several servers need a database server; both when it also
        // has to run on one machine or in tests without one.
        "database" => Some(
            match (yes("db_concurrent") || yes("db_scale"), yes("db_local")) {
                (true, true) => "both",
                (true, false) => "postgres",
                (false, _) => "sqlite",
            }
            .to_string(),
        ),
        // The stack for the scope's database: both engines are one stack.
        "database-stack" => {
            let want = match text(&scope["database"]).as_str() {
                "both" => "postgres-sqlite".to_string(),
                other => other.to_string(),
            };
            choices.iter().any(|c| c.value == want).then_some(want)
        }
        "platform" => Some(
            match (text(&scope["complexity"]).as_str(), text(&scope["kind"]).as_str()) {
                ("landing", _) => "landing-page",
                (_, "backend") => "server",
                _ => "web-app",
            }
            .to_string(),
        ),
        "server" => match text(&scope["kind"]).as_str() {
            "" => None,
            kind => Some((kind != "frontend").to_string()),
        },
        "has-database" => match text(&scope["database"]).as_str() {
            "" | "none" => scope.get("kind").map(|_| "false".to_string()),
            _ => Some("true".into()),
        },
        // The first place you said it's published that's also a host here.
        "host" => scope["publish"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .find(|p| choices.iter().any(|c| c.value == *p))
            .map(str::to_string),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_database_follows_the_answers() {
        let db = |c: bool, s: bool, l: bool| {
            recommend("database", &json!({"scope": {"db_concurrent": c, "db_scale": s, "db_local": l}}), &[])
        };
        assert_eq!(db(false, false, false).as_deref(), Some("sqlite"));
        assert_eq!(db(true, false, false).as_deref(), Some("postgres"));
        assert_eq!(db(false, true, true).as_deref(), Some("both"));
    }

    #[test]
    fn the_database_stack_follows_the_scope() {
        let stacks: Vec<Choice> = ["postgres", "postgres-sqlite", "sqlite"]
            .iter()
            .map(|s| Choice { value: s.to_string(), label: s.to_string() })
            .collect();
        let pick = |db: &str| recommend("database-stack", &json!({"scope": {"database": db}}), &stacks);
        assert_eq!(pick("both").as_deref(), Some("postgres-sqlite"));
        assert_eq!(pick("postgres").as_deref(), Some("postgres"));
        assert_eq!(pick("sqlite").as_deref(), Some("sqlite"));
        assert_eq!(recommend("database-stack", &json!({"scope": {"database": "postgres"}}), &[]), None);
    }

    #[test]
    fn the_platform_and_host_follow_the_scope() {
        let root = json!({"scope": {"complexity": "landing", "kind": "frontend", "publish": ["npm", "cloudflare"]}});
        assert_eq!(recommend("platform", &root, &[]).as_deref(), Some("landing-page"));
        assert_eq!(recommend("server", &root, &[]).as_deref(), Some("false"));
        let hosts = [Choice { value: "cloudflare".into(), label: "Cloudflare".into() }];
        assert_eq!(recommend("host", &root, &hosts).as_deref(), Some("cloudflare"));
    }
}
