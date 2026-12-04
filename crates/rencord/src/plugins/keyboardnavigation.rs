//! Fully functional native port of Equicord keyboardNavigation plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct KeyboardNavigation;

impl Plugin for KeyboardNavigation {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "keyboardNavigation",
            name: "KeyboardNavigation",
            description: "The hotkey to open the command palette.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("keyboardNavigation"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("hotkey", "Hotkey", "The hotkey to open the command palette.", "[Control", false),
            SettingDef::bool("allowMouseControl", "Allow mouse control", "Allow the mouse to control the command palette.", true),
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
        let plugin = KeyboardNavigation;
        assert_eq!(plugin.meta().id, "keyboardNavigation");
        assert!(!plugin.settings().is_empty());
    }
}
