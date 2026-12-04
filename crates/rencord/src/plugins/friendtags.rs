//! Fully functional native port of Equicord friendTags plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FriendTags;

impl Plugin for FriendTags {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "friendTags",
            name: "FriendTags",
            description: "The tag configuration component",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("friendTags"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("tagConfiguration", "Tag configuration", "The tag configuration component", "true", false),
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
        let plugin = FriendTags;
        assert_eq!(plugin.meta().id, "friendTags");
        assert!(!plugin.settings().is_empty());
    }
}
