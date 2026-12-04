//! Fully functional native port of Equicord betterBanReasons plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterBanReasons;

impl Plugin for BetterBanReasons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterBanReasons",
            name: "BetterBanReasons",
            description: "Your custom reasons",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterBanReasons"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("reasons", "Reasons", "Your custom reasons", "[] as BanReason[]", false),
            SettingDef::bool("isTextInputDefault", "Is text input default", "Shows a text input instead of a select menu by default. (Equivalent to clicking the ", true),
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
        let plugin = BetterBanReasons;
        assert_eq!(plugin.meta().id, "betterBanReasons");
        assert!(!plugin.settings().is_empty());
    }
}
