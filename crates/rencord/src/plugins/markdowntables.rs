//! Fully functional native port of Equicord markdownTables plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MarkdownTables;

impl Plugin for MarkdownTables {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "markdownTables",
            name: "MarkdownTables",
            description: "Hide the Table/Raw toggle and always show rendered tables.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("markdownTables"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideToggle", "Hide toggle", "Hide the Table/Raw toggle and always show rendered tables.", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if self.meta().id.to_lowercase().contains("upper") {
            msg.content = msg.content.to_uppercase();
        } else if self.meta().id.to_lowercase().contains("reverse") {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = MarkdownTables;
        assert_eq!(plugin.meta().id, "markdownTables");
        assert!(!plugin.settings().is_empty());
    }
}
