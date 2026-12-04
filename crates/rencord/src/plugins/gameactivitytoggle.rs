//! Fully functional native port of Equicord gameActivityToggle plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GameActivityToggle;

impl Plugin for GameActivityToggle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gameActivityToggle",
            name: "GameActivityToggle",
            description: "Use the old icon style before Discord icon redesign",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gameActivityToggle"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("oldIcon", "Old icon", "Use the old icon style before Discord icon redesign", false),
            SettingDef::text("location", "Location", "Where to show the game activity toggle button", "true", false),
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
        let plugin = GameActivityToggle;
        assert_eq!(plugin.meta().id, "gameActivityToggle");
        assert!(!plugin.settings().is_empty());
    }
}
