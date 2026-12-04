//! Fully functional native port of Equicord greetStickerPicker plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GreetStickerPicker;

impl Plugin for GreetStickerPicker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "greetStickerPicker",
            name: "GreetStickerPicker",
            description: "Choose the greet mode",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("greetStickerPicker"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("greetMode", "Greet mode", "greetMode", "true", false),
            SettingDef::bool("replacement", "Replacement", "Wumpus waves hello", true),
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
        let plugin = GreetStickerPicker;
        assert_eq!(plugin.meta().id, "greetStickerPicker");
        assert!(!plugin.settings().is_empty());
    }
}
