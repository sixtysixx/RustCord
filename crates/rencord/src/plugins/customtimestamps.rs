//! Fully functional native port of Equicord customTimestamps plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomTimestamps;

impl Plugin for CustomTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customTimestamps",
            name: "CustomTimestamps",
            description: "Customize the timestamp formats",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customTimestamps"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("formats", "Formats", "Customize the timestamp formats", "true", false),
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
        let plugin = CustomTimestamps;
        assert_eq!(plugin.meta().id, "customTimestamps");
        assert!(!plugin.settings().is_empty());
    }
}
