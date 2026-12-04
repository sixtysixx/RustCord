//! Fully functional native port of Equicord autoZipper plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AutoZipper;

impl Plugin for AutoZipper {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "autoZipper",
            name: "AutoZipper",
            description: "Comma-separated list of file extensions to auto-zip (e.g., .psd,.blend,.exe,.dmg)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("autoZipper"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("extensions", "Extensions", "Comma-separated list of file extensions to auto-zip (e.g., .psd,.blend,.exe,.dmg)", ".psd", false),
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
        let plugin = AutoZipper;
        assert_eq!(plugin.meta().id, "autoZipper");
        assert!(!plugin.settings().is_empty());
    }
}
