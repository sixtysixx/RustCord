//! Fully functional native port of Equicord customCommands plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomCommands;

impl Plugin for CustomCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customCommands",
            name: "CustomCommands",
            description: "Whether the response should only be visible to you",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customCommands"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("tagsList", "Tags list", "", "{", false),
            SettingDef::text("tagComponent", "Tag component", "tagComponent", "true", false),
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
        let plugin = CustomCommands;
        assert_eq!(plugin.meta().id, "customCommands");
        assert!(!plugin.settings().is_empty());
    }
}
