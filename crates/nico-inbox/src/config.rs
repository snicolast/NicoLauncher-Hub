//! config.toml, next to the exe (or the path given with --config). It holds
//! the only secret of the mailbox, the ntfy topic: it stays on the server.

use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Where launchers send to. Tailscale Funnel publishes this one.
    #[serde(default = "default_public")]
    pub public: String,
    /// The panel to read the messages. Only for your own machines: Tailscale
    /// serve (without funnel) points at it.
    #[serde(default = "default_panel")]
    pub panel: String,
    /// Messages, blocked senders and the log. Relative to the config file.
    #[serde(default = "default_data")]
    pub data: PathBuf,
    /// How hard the launcher's sum is (see pow.rs). 20 takes a PC well under a
    /// second; each one more doubles it.
    #[serde(default = "default_bits")]
    pub pow_bits: u32,
    /// Use the first address of X-Forwarded-For as the sender's address. Right
    /// behind Tailscale or another proxy on the same machine; wrong if the
    /// public port is reachable directly.
    #[serde(default = "yes")]
    pub trust_forwarded: bool,
    #[serde(default)]
    pub limits: Limits,
    #[serde(default)]
    pub ntfy: Option<Ntfy>,
    /// The issues of your repositories in the panel (github.rs).
    #[serde(default)]
    pub github: Option<Github>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Github {
    /// A read-only token (fine-grained, "Public repositories"): 5000
    /// questions an hour instead of 60. It stays in this file.
    #[serde(default)]
    pub token: Option<String>,
    /// Your GitHub name. By default, the owner of the first repository.
    #[serde(default)]
    pub login: Option<String>,
    /// Minutes between checks (at least 2; 10 without a token).
    #[serde(default = "default_every")]
    pub every: u64,
    /// Also pull requests opened by others.
    #[serde(default = "yes")]
    pub pulls: bool,
    /// A notice on the phone (ntfy) for new issues and comments by others.
    #[serde(default = "yes")]
    pub notify: bool,
    /// GitHub's API. Only changed to test against a stand-in.
    #[serde(default = "default_api")]
    pub api: String,
    pub repos: Vec<Repo>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repo {
    /// owner/name
    pub repo: String,
    /// How the panel calls it, e.g. "Nico SR2".
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// Messages one sender (address or launcher) may send in an hour, and in a day.
    pub per_hour: u32,
    pub per_day: u32,
    /// Messages kept from everyone together in a day. Past it, launchers are
    /// told to try later (they keep the message and send it later).
    pub global_per_day: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { per_hour: 5, per_day: 20, global_per_day: 300 }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ntfy {
    /// The topic's full address, e.g. https://ntfy.sh/<long random name>.
    /// Anyone who knows it can read the notices: keep it to yourself.
    pub url: String,
    /// An access token, for a reserved topic or your own ntfy server.
    #[serde(default)]
    pub token: Option<String>,
    /// The whole message in the notice. Off: only its kind, game and title.
    #[serde(default)]
    pub full_text: bool,
    /// Opened when you tap the notice: the panel's address in your tailnet.
    #[serde(default)]
    pub click: Option<String>,
}

fn default_public() -> String {
    "127.0.0.1:8787".into()
}
fn default_panel() -> String {
    "127.0.0.1:8788".into()
}
fn default_data() -> PathBuf {
    "data".into()
}
fn default_bits() -> u32 {
    20
}
fn default_every() -> u64 {
    5
}
fn default_api() -> String {
    "https://api.github.com".into()
}
fn yes() -> bool {
    true
}

impl Config {
    pub fn load(path: &Path) -> Result<Config, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut config: Config = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if config.data.is_relative() {
            config.data = path.parent().unwrap_or(Path::new(".")).join(&config.data);
        }
        if let Some(g) = &config.github {
            if let Some(r) = g.repos.iter().find(|r| r.repo.split('/').count() != 2 || r.repo.chars().any(|c| !(c.is_ascii_alphanumeric() || "-_./".contains(c)))) {
                return Err(format!("{}: [github] repos: \"{}\" is not owner/name", path.display(), r.repo));
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_is_valid() {
        let c: Config = toml::from_str(include_str!("../config.example.toml")).unwrap();
        let g = c.github.unwrap();
        assert_eq!(g.repos.len(), 5);
        assert_eq!(g.every, 5);
        assert!(g.pulls && g.notify);
    }
}
