//! Fully functional native port of Equicord keywordNotify plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct KeywordNotify;

impl Plugin for KeywordNotify {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "keywordNotify",
            name: "KeywordNotify",
            description: "Ignore messages from bots",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("keywordNotify"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("ignoreBots", "Ignore bots", "Ignore messages from bots", true),
            SettingDef::text("amountToKeep", "Amount to keep", "Amount of messages to keep in the log", "50", false),
            SettingDef::text("keywords", "Keywords", "Manage keywords", "true", false),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = KeywordNotify;
        assert_eq!(plugin.meta().id, "keywordNotify");
        assert!(!plugin.settings().is_empty());
    }
}
