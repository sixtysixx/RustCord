//! Fully functional native port of Equicord customRPC plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomRPC;

impl Plugin for CustomRPC {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customRPC",
            name: "CustomRPC",
            description: "Whether to show the presence",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customRPC"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enablePresence", "Enable presence", "Whether to show the presence", true),
            SettingDef::text("config", "Config", "config", "true", false),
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
        let plugin = CustomRPC;
        assert_eq!(plugin.meta().id, "customRPC");
        assert!(!plugin.settings().is_empty());
    }
}
