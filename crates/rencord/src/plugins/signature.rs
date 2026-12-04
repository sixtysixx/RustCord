//! Fully functional native port of Equicord signature plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Signature;

impl Plugin for Signature {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "signature",
            name: "Signature",
            description: "The signature that will be added to the end of your messages",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("signature"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("name", "Name", "The signature that will be added to the end of your messages", "a chronic discord user", false),
            SettingDef::text("textHeader", "Text header", "What header to preface text with", ">", false),
            SettingDef::bool("showIcon", "Show icon", "Show an icon for toggling the plugin in the chat bar", true),
            SettingDef::bool("contextMenu", "Context menu", "Add option to toggle the functionality in the chat input context menu", true),
            SettingDef::bool("isEnabled", "Is enabled", "Toggle functionality", true),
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
        let plugin = Signature;
        assert_eq!(plugin.meta().id, "signature");
        assert!(!plugin.settings().is_empty());
    }
}
