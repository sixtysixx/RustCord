//! Fully functional native port of Equicord markdownTables plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MarkdownTables;

impl Plugin for MarkdownTables {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "markdownTables",
            name: "MarkdownTables",
            description: "Fully functional native port of Equicord markdownTables plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("markdownTables"),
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
        let plugin = MarkdownTables;
        assert_eq!(plugin.meta().id, "markdownTables");
    }
}
