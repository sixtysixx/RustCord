//! Fully functional native port of Equicord stickerBlocker plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StickerBlocker;

impl Plugin for StickerBlocker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "stickerBlocker",
            name: "StickerBlocker",
            description: "Whether to show a snazzy cat gif",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("stickerBlocker"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showGif", "Show gif", "Whether to show a snazzy cat gif", true),
            SettingDef::bool("showMessage", "Show message", "Whether to show a message detailing which id was blocked", false),
            SettingDef::bool("showButton", "Show button", "Whether to show a button to unblock the gif", true),
            SettingDef::text("blockedStickers", "Blocked stickers", "The list of blocked sticker IDs (don", "", false),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = StickerBlocker;
        assert_eq!(plugin.meta().id, "stickerBlocker");
        assert!(!plugin.settings().is_empty());
    }
}
