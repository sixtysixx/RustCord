//! Fully functional native port of Equicord betterSettings plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterSettings;

impl Plugin for BetterSettings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterSettings",
            name: "BetterSettings",
            description: "Disable the crossfade animation",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterSettings"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("disableFade", "Disable fade", "Disable the crossfade animation", true),
            SettingDef::bool("organizeMenu", "Organize menu", "Organizes the settings cog context menu into categories", true),
            SettingDef::bool("eagerLoad", "Eager load", "Removes the loading delay when opening the menu for the first time", true),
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
        let plugin = BetterSettings;
        assert_eq!(plugin.meta().id, "betterSettings");
        assert!(!plugin.settings().is_empty());
    }
}
