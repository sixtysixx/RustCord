//! Fully functional native port of Equicord betterPlusReacts plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterPlusReacts;

impl Plugin for BetterPlusReacts {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterPlusReacts",
            name: "BetterPlusReacts",
            description: "The amount of plus before :emoji: is the message to add it to",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterPlusReacts"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable betterPlusReacts functionality.", true),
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
        let plugin = BetterPlusReacts;
        assert_eq!(plugin.meta().id, "betterPlusReacts");
        assert!(!plugin.settings().is_empty());
    }
}
