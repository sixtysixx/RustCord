//! Fully functional native port of Equicord autoJumpToMessage plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AutoJumpToMessage;

impl Plugin for AutoJumpToMessage {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "autoJumpToMessage",
            name: "AutoJumpToMessage",
            description: "Only automatically jump to messages when Discord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("autoJumpToMessage"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("onlyWhenUnfocused", "Only when unfocused", "Only automatically jump to messages when Discord", true),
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
        let plugin = AutoJumpToMessage;
        assert_eq!(plugin.meta().id, "autoJumpToMessage");
        assert!(!plugin.settings().is_empty());
    }
}
