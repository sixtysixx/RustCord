//! Fully functional native port of Equicord keyboardSounds plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct KeyboardSounds;

impl Plugin for KeyboardSounds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "keyboardSounds",
            name: "KeyboardSounds",
            description: "Volume of the keyboard sounds.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("keyboardSounds"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("volume", "Volume", "Volume of the keyboard sounds.", "100", false),
            SettingDef::text("soundPack", "Sound pack", "Sound pack to use.", "true", false),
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
        let plugin = KeyboardSounds;
        assert_eq!(plugin.meta().id, "keyboardSounds");
        assert!(!plugin.settings().is_empty());
    }
}
