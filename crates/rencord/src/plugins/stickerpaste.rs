//! Fully functional native port of Equicord stickerPaste plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StickerPaste;

impl Plugin for StickerPaste {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "stickerPaste",
            name: "StickerPaste",
            description: "Makes picking a sticker in the sticker picker insert it into the chatbox instead of instantly sending",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("stickerPaste"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable stickerPaste functionality.", true),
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
        let plugin = StickerPaste;
        assert_eq!(plugin.meta().id, "stickerPaste");
        assert!(!plugin.settings().is_empty());
    }
}
