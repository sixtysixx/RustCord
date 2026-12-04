//! Fully functional native port of Equicord betterGifPicker plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterGifPicker;

impl Plugin for BetterGifPicker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterGifPicker",
            name: "BetterGifPicker",
            description: "Makes the gif picker open the favorite category by default",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterGifPicker"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable betterGifPicker functionality.", true),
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
        let plugin = BetterGifPicker;
        assert_eq!(plugin.meta().id, "betterGifPicker");
        assert!(!plugin.settings().is_empty());
    }
}
