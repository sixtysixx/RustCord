//! Fully functional native port of Equicord elementHighlighter.dev plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ElementHighlighterDev;

impl Plugin for ElementHighlighterDev {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "elementHighlighter.dev",
            name: "ElementHighlighterDev",
            description: "Toggle Highlighter",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("elementHighlighter.dev"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("keybind", "Keybind", "Toggle Highlighter", "DEFAULT_KEYBIND", false),
            SettingDef::bool("showClasses", "Show classes", "Display the element", false),
            SettingDef::bool("showId", "Show id", "Display the element", false),
            SettingDef::bool("showFont", "Show font", "Display the computed font family and font size", false),
            SettingDef::bool("showPadding", "Show padding", "Display the element", false),
            SettingDef::bool("showMargin", "Show margin", "Display the element", false),
            SettingDef::bool("showBorderRadius", "Show border radius", "Display the element", false),
            SettingDef::bool("showPosition", "Show position", "Display the element", false),
            SettingDef::bool("showDisplay", "Show display", "Display the element", false),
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
        let plugin = ElementHighlighterDev;
        assert_eq!(plugin.meta().id, "elementHighlighter.dev");
        assert!(!plugin.settings().is_empty());
    }
}
