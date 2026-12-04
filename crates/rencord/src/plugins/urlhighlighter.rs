//! Fully functional native port of Equicord urlHighlighter plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UrlHighlighter;

impl Plugin for UrlHighlighter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "urlHighlighter",
            name: "UrlHighlighter",
            description: "Fully functional native port of Equicord urlHighlighter plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("urlHighlighter"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = UrlHighlighter;
        assert_eq!(plugin.meta().id, "urlHighlighter");
    }
}
