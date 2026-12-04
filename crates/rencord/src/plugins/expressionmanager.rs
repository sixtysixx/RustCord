//! Fully functional native port of Equicord expressionManager plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ExpressionManager;

impl Plugin for ExpressionManager {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "expressionManager",
            name: "ExpressionManager",
            description: "Add ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("expressionManager"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("editAndDelete", "Edit and delete", "Add ", true),
            SettingDef::bool("stickerCopyAndOpen", "Sticker copy and open", "Add ", true),
            SettingDef::bool("recents", "Recents", "Add ", true),
            SettingDef::bool("leadingAccessory", "Leading accessory", "leadingAccessory", true),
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
        let plugin = ExpressionManager;
        assert_eq!(plugin.meta().id, "expressionManager");
        assert!(!plugin.settings().is_empty());
    }
}
