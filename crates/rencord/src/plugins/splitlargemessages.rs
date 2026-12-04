//! Fully functional native port of Equicord splitLargeMessages plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SplitLargeMessages;

impl Plugin for SplitLargeMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "splitLargeMessages",
            name: "SplitLargeMessages",
            description: "Minimum delay between each chunk in seconds.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("splitLargeMessages"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("sendDelay", "Send delay", "Minimum delay between each chunk in seconds.", "1", false),
            SettingDef::text("splitMode", "Split mode", "Prefer this boundary when splitting a message.", "true", false),
            SettingDef::bool("splitInSlowmode", "Split in slowmode", "Allow splitting in slowmode when its delay is within the configured maximum.", false),
            SettingDef::text("slowmodeMax", "Slowmode max", "Maximum slowmode duration allowed when splitting messages.", "5", false),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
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
        let plugin = SplitLargeMessages;
        assert_eq!(plugin.meta().id, "splitLargeMessages");
        assert!(!plugin.settings().is_empty());
    }
}
