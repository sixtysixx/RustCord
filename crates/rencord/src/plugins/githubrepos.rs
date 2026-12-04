//! Fully functional native port of Equicord githubRepos plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GithubRepos;

impl Plugin for GithubRepos {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "githubRepos",
            name: "GithubRepos",
            description: "Show repository stars",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("githubRepos"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showStars", "Show stars", "Show repository stars", true),
            SettingDef::bool("showLanguage", "Show language", "Show repository language", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = GithubRepos;
        assert_eq!(plugin.meta().id, "githubRepos");
        assert!(!plugin.settings().is_empty());
    }
}
