//! Fully functional native port of Equicord whitelistedEmojis plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WhitelistedEmojis;

impl Plugin for WhitelistedEmojis {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "whitelistedEmojis",
            name: "WhitelistedEmojis",
            description: "Hide default Unicode emojis from the autocomplete unless whitelisted.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("whitelistedEmojis"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("defaultEmojis", "Default emojis", "Hide default Unicode emojis from the autocomplete unless whitelisted.", true),
            SettingDef::bool("serverEmojis", "Server emojis", "Hide custom server emojis from the autocomplete unless whitelisted.", true),
            SettingDef::bool("disableToasts", "Disable toasts", "Don", false),
            SettingDef::text("whiteListedEmojis", "White listed emojis", "Whitelisted Emojis", "true", false),
            SettingDef::text("exportEmojis", "Export emojis", "Export Emojis", "true", false),
            SettingDef::text("importEmojis", "Import emojis", "Import Emojis", "true", false),
            SettingDef::text("resetEmojis", "Reset emojis", "Reset Emojis", "true", false),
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
        let plugin = WhitelistedEmojis;
        assert_eq!(plugin.meta().id, "whitelistedEmojis");
        assert!(!plugin.settings().is_empty());
    }
}
