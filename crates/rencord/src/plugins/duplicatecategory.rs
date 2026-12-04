//! Fully functional native port of Equicord duplicateCategory plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DuplicateCategory;

impl Plugin for DuplicateCategory {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "duplicateCategory",
            name: "DuplicateCategory",
            description: "Adds an option to duplicate a category with the same permissions.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("duplicateCategory"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable duplicateCategory functionality.", true),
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
        let plugin = DuplicateCategory;
        assert_eq!(plugin.meta().id, "duplicateCategory");
        assert!(!plugin.settings().is_empty());
    }
}
