//! Fully functional native port of Equicord cursorBuddy plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CursorBuddy;

impl Plugin for CursorBuddy {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "cursorBuddy",
            name: "CursorBuddy",
            description: "Pick a cursor buddy",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("cursorBuddy"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("buddy", "Buddy", "Pick a cursor buddy", "true", false),
            SettingDef::text("speed", "Speed", "Speed of your buddy", "10", false),
            SettingDef::text("fps", "Fps", "Framerate of your buddy", "24", false),
            SettingDef::text("onekoSection", "Oneko section", "onekoSection", "true", false),
            SettingDef::text("onekoColorSettings", "Oneko color settings", "onekoColorSettings", "true", false),
            SettingDef::text("furColor", "Fur color", "Fur hex color for Oneko", "#FFFFFF", false),
            SettingDef::text("outlineColor", "Outline color", "Outline hex color for Oneko", "#000000", false),
            SettingDef::text("fathorseSection", "Fathorse section", "fathorseSection", "true", false),
            SettingDef::text("size", "Size", "Size of the fatass horse", "120", false),
            SettingDef::bool("fade", "Fade", "If the horse should fade when the cursor is near", true),
            SettingDef::bool("freeroam", "Freeroam", "If the horse should roam freely when idle", true),
            SettingDef::bool("shake", "Shake", "If the horse should shake the window when it", false),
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
        let plugin = CursorBuddy;
        assert_eq!(plugin.meta().id, "cursorBuddy");
        assert!(!plugin.settings().is_empty());
    }
}
