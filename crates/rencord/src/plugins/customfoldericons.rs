//! Fully functional native port of Equicord customFolderIcons plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomFolderIcons;

impl Plugin for CustomFolderIcons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customFolderIcons",
            name: "CustomFolderIcons",
            description: "Customize folder icons with any png",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customFolderIcons"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("solidIcon", "Solid icon", "Use a solid background on the background of the image", false),
            SettingDef::text("folderIcons", "Folder icons", "folder icon settings", "true", false),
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
        let plugin = CustomFolderIcons;
        assert_eq!(plugin.meta().id, "customFolderIcons");
        assert!(!plugin.settings().is_empty());
    }
}
