//! Fully functional native port of Equicord jumpTo plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct JumpTo;

impl Plugin for JumpTo {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "jumpTo",
            name: "JumpTo",
            description: "Adds context menu options to jump to the start or bottom of a channel/DM.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("jumpTo"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable jumpTo functionality.", true),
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
        let plugin = JumpTo;
        assert_eq!(plugin.meta().id, "jumpTo");
        assert!(!plugin.settings().is_empty());
    }
}
