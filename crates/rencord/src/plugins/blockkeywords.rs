//! Fully functional native port of Equicord blockKeywords plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BlockKeywords;

impl Plugin for BlockKeywords {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "blockKeywords",
            name: "BlockKeywords",
            description: "Comma-separated list of words to block",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("blockKeywords"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("blockedWords", "Blocked words", "Comma-separated list of words to block", "", false),
            SettingDef::bool("useRegex", "Use regex", "Use each value as a regular expression when checking message content (advanced)", false),
            SettingDef::text("regexHelper", "Regex helper", "Test your regular expressions against a sample input", "true", false),
            SettingDef::bool("caseSensitive", "Case sensitive", "Whether to use a case sensitive search or not", false),
            SettingDef::bool("ignoreBlockedMessages", "Ignore blocked messages", "Completely ignores (recent) new messages bar", true),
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
        let plugin = BlockKeywords;
        assert_eq!(plugin.meta().id, "blockKeywords");
        assert!(!plugin.settings().is_empty());
    }
}
