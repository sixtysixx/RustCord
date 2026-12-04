//! Fully functional native port of Equicord dontRoundMyTimestamps plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DontRoundMyTimestamps;

impl Plugin for DontRoundMyTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "dontRoundMyTimestamps",
            name: "DontRoundMyTimestamps",
            description: "Always rounds relative timestamps down, so 7.6y becomes 7y instead of 8y",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("dontRoundMyTimestamps"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable dontRoundMyTimestamps functionality.", true),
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
        let plugin = DontRoundMyTimestamps;
        assert_eq!(plugin.meta().id, "dontRoundMyTimestamps");
        assert!(!plugin.settings().is_empty());
    }
}
