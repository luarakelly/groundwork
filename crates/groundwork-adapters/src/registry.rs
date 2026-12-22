//! Looking versions up on npm, PyPI, crates.io and GitHub releases, with ureq.

use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use groundwork_contracts::Registry;
use serde_json::Value;
use ureq::Agent;
use ureq::tls::{TlsConfig, TlsProvider};

pub struct Http {
    agent: Agent,
}

impl Http {
    pub fn new() -> Http {
        let config = Agent::config_builder()
            .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).build())
            .timeout_global(Some(Duration::from_secs(15)))
            .http_status_as_error(false)
            .user_agent(concat!("groundwork/", env!("CARGO_PKG_VERSION")))
            .build();
        Http { agent: config.into() }
    }

    fn json(&self, url: &str) -> Result<Value> {
        let mut response =
            self.agent.get(url).header("Accept", "application/json").call().map_err(|e| anyhow!("{e}"))?;
        let status = response.status();
        if status.as_u16() == 404 {
            bail!("not found");
        }
        if !status.is_success() {
            bail!("{url} answered {status}");
        }
        response.body_mut().read_json::<Value>().map_err(|e| anyhow!("{e}"))
    }
}

impl Default for Http {
    fn default() -> Self {
        Http::new()
    }
}

/// `@scope/name` is one path segment on npm.
fn npm_name(name: &str) -> String {
    name.replace('/', "%2F")
}

impl Registry for Http {
    fn latest(&self, registry: &str, name: &str) -> Result<String> {
        let field = |v: &Value, path: &[&str]| -> Result<String> {
            path.iter()
                .try_fold(v, |v, k| v.get(*k))
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| anyhow!("no version in the answer"))
        };
        match registry {
            "npm" => field(&self.json(&format!("https://registry.npmjs.org/{}/latest", npm_name(name)))?, &["version"]),
            "pypi" => field(&self.json(&format!("https://pypi.org/pypi/{name}/json"))?, &["info", "version"]),
            "crates" => {
                field(&self.json(&format!("https://crates.io/api/v1/crates/{name}"))?, &["crate", "max_stable_version"])
            }
            other => match other.strip_prefix("github:") {
                Some(repo) => {
                    field(&self.json(&format!("https://api.github.com/repos/{repo}/releases/latest"))?, &["tag_name"])
                }
                None => bail!("unknown registry {other}"),
            },
        }
    }
}

/// `--offline`: nothing is looked up.
pub struct Offline;

impl Registry for Offline {
    fn latest(&self, _: &str, _: &str) -> Result<String> {
        bail!("offline")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scoped_npm_names_are_one_segment() {
        assert_eq!(npm_name("@vitejs/plugin-react"), "@vitejs%2Fplugin-react");
    }
}
