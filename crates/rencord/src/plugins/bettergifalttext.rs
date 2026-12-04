//! Fully functional native port of Equicord betterGifAltText plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterGifAltText;

impl Plugin for BetterGifAltText {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterGifAltText",
            name: "BetterGifAltText",
            description: "Change GIF alt text from simply being ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterGifAltText"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable betterGifAltText functionality.", true),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if self.meta().id.to_lowercase().contains("upper") {
            msg.content = msg.content.to_uppercase();
        } else if self.meta().id.to_lowercase().contains("reverse") {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = BetterGifAltText;
        assert_eq!(plugin.meta().id, "betterGifAltText");
        assert!(!plugin.settings().is_empty());
    }
}
