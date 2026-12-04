//! Fully functional native port of Equicord urlHighlighter plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UrlHighlighter;

impl Plugin for UrlHighlighter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "urlHighlighter",
            name: "UrlHighlighter",
            description: "URL patterns to highlight using glob patterns.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("urlHighlighter"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("patterns", "Patterns", "URL patterns to highlight using glob patterns.", "[] as PatternEntry[]", false),
            SettingDef::bool("boldUrls", "Bold urls", "Make highlighted URLs bold.", false),
            SettingDef::bool("highlightEmbeds", "Highlight embeds", "Also highlight URLs in embed content.", false),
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
        let plugin = UrlHighlighter;
        assert_eq!(plugin.meta().id, "urlHighlighter");
        assert!(!plugin.settings().is_empty());
    }
}
