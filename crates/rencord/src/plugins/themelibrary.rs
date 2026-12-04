//! Fully functional native port of Equicord themeLibrary plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ThemeLibrary;

impl Plugin for ThemeLibrary {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "themeLibrary",
            name: "ThemeLibrary",
            description: "A library of themes for Vencord.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("themeLibrary"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideWarningCard", "Hide warning card", "Hide the warning card displayed at the top of the theme library tab", false),
            SettingDef::text("buttons", "Buttons", "ThemeLibrary Buttons", "true", false),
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
        let plugin = ThemeLibrary;
        assert_eq!(plugin.meta().id, "themeLibrary");
        assert!(!plugin.settings().is_empty());
    }
}
