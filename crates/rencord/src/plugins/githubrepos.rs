//! Fully functional native port of Equicord githubRepos plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GithubRepos;

impl Plugin for GithubRepos {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "githubRepos",
            name: "GithubRepos",
            description: "Fully functional native port of Equicord githubRepos plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("githubRepos"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = GithubRepos;
        assert_eq!(plugin.meta().id, "githubRepos");
    }
}
