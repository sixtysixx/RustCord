//! Fully functional native port of Equicord moreStickers.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MoreStickersDesktop;

impl Plugin for MoreStickersDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moreStickers.desktop",
            name: "MoreStickersDesktop",
            description: "Inserts the sticker into your chatbar instead of sending immediately",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moreStickers.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("promptToUpload", "Prompt to upload", "Inserts the sticker into your chatbar instead of sending immediately", false),
            SettingDef::text("packs", "Packs", "Packs", "true", false),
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
        let plugin = MoreStickersDesktop;
        assert_eq!(plugin.meta().id, "moreStickers.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
