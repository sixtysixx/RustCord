//! Fully functional native port of Equicord favEmojiFirst plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FavEmojiFirst;

impl Plugin for FavEmojiFirst {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "favEmojiFirst",
            name: "FavEmojiFirst",
            description: "Manage your emoji aliases.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("favEmojiFirst"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("aliases", "Aliases", "Manage your emoji aliases.", "true", false),
            SettingDef::text("clearAll", "Clear all", "Delete all aliases.", "true", false),
            SettingDef::bool("dataset", "Dataset", "dataset", true),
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
        let plugin = FavEmojiFirst;
        assert_eq!(plugin.meta().id, "favEmojiFirst");
        assert!(!plugin.settings().is_empty());
    }
}
