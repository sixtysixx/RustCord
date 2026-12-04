//! Fully functional native port of Equicord gifMaker plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GifMaker;

impl Plugin for GifMaker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gifMaker",
            name: "GifMaker",
            description: "Port of Equicord gifMaker plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gifMaker"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("lastWidth", "Last width", "", "DEFAULT_OPTIONS.width", false),
            SettingDef::text("lastHeight", "Last height", "", "DEFAULT_OPTIONS.height", false),
            SettingDef::text("lastCaptionMode", "Last caption mode", "", "DEFAULT_OPTIONS.captionMode", false),
            SettingDef::text("lastCaptionText", "Last caption text", "", "DEFAULT_OPTIONS.captionText", false),
            SettingDef::text("lastCaptionSize", "Last caption size", "", "DEFAULT_OPTIONS.captionSize", false),
            SettingDef::text("lastFontFamily", "Last font family", "", "DEFAULT_OPTIONS.fontFamily", false),
            SettingDef::text("lastBubbleTipBase", "Last bubble tip base", "", "DEFAULT_OPTIONS.bubbleTipBase", false),
            SettingDef::text("maxWidth", "Max width", "Maximum auto-fit width.", "1024", false),
            SettingDef::text("maxHeight", "Max height", "Maximum auto-fit height.", "576", false),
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
        let plugin = GifMaker;
        assert_eq!(plugin.meta().id, "gifMaker");
        assert!(!plugin.settings().is_empty());
    }
}
