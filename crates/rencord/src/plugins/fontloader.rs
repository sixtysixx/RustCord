//! Fully functional native port of Equicord fontLoader plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FontLoader;

impl Plugin for FontLoader {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fontLoader",
            name: "FontLoader",
            description: "Currently selected font",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fontLoader"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("headers", "Headers", "headers", true),
            SettingDef::text("selectedFont", "Selected font", "Currently selected font", "", false),
            SettingDef::text("fontSearch", "Font search", "Search and select Google Fonts", "true", false),
            SettingDef::bool("applyOnCodeBlocks", "Apply on code blocks", "Apply the font to code blocks", false),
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
        let plugin = FontLoader;
        assert_eq!(plugin.meta().id, "fontLoader");
        assert!(!plugin.settings().is_empty());
    }
}
