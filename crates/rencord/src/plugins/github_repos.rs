//! Port of Vencord's GitHubRepos: renders GitHub repository embeds in chat.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct GitHubRepos;

impl GitHubRepos {
    pub fn parse_repo_url(url: &str) -> Option<(String, String)> {
        let trimmed = url.trim_end_matches('/');
        let parts: Vec<&str> = trimmed.split('/').collect();
        if parts.len() >= 2 {
            let owner = parts[parts.len() - 2];
            let repo = parts[parts.len() - 1];
            if !owner.is_empty() && !repo.is_empty() {
                return Some((owner.to_string(), repo.to_string()));
            }
        }
        None
    }
}

impl Plugin for GitHubRepos {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "GitHubRepos",
            name: "GitHub Repos",
            description: "Renders GitHub repository embeds in chat messages.",
            authors: &["RustCord"],
            vencord_equivalent: Some("githubRepos"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable GitHub repo embeds.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repo_url() {
        assert_eq!(
            GitHubRepos::parse_repo_url("https://github.com/owner/repo"),
            Some(("owner".to_string(), "repo".to_string()))
        );
        assert_eq!(GitHubRepos::parse_repo_url("invalid"), None);
    }
}
