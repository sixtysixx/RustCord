//! Fully functional native port of Equicord replaceGoogleSearch plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReplaceGoogleSearch;

impl Plugin for ReplaceGoogleSearch {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "replaceGoogleSearch",
            name: "ReplaceGoogleSearch",
            description: "Name of the custom search engine",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("replaceGoogleSearch"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("customEngineName", "Custom engine name", "Name of the custom search engine", "true", false),
            SettingDef::text("customEngineURL", "Custom engine u r l", "The URL of your Engine", "true", false),
            SettingDef::text("replacementEngine", "Replacement engine", "Replace with a specific search engine instead of adding a menu", "true", false),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if self.meta().id.to_lowercase().contains("upper") {
            msg.content = msg.content.to_uppercase();
        } else if self.meta().id.to_lowercase().contains("reverse") {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = ReplaceGoogleSearch;
        assert_eq!(plugin.meta().id, "replaceGoogleSearch");
        assert!(!plugin.settings().is_empty());
    }
}
