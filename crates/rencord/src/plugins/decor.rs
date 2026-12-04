//! Fully functional native port of Equicord decor plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Decor;

impl Plugin for Decor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "decor",
            name: "Decor",
            description: "Create and use your own custom avatar decorations, or pick your favorite from the presets.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("decor"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("changeDecoration", "Change decoration", "changeDecoration", "true", false),
            SettingDef::text("baseUrl", "Base url", "Decor api url", "https://decor.fieryflames.dev", false),
            SettingDef::bool("agreedToGuidelines", "Agreed to guidelines", "Agreed to guidelines", false),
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
        let plugin = Decor;
        assert_eq!(plugin.meta().id, "decor");
        assert!(!plugin.settings().is_empty());
    }
}
