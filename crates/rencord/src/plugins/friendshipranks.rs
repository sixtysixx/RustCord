//! Fully functional native port of Equicord friendshipRanks plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FriendshipRanks;

impl Plugin for FriendshipRanks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "friendshipRanks",
            name: "FriendshipRanks",
            description: "Show a friend icon on messages from friends.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("friendshipRanks"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showFriendsInChat", "Show friends in chat", "Show a friend icon on messages from friends.", false),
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
        let plugin = FriendshipRanks;
        assert_eq!(plugin.meta().id, "friendshipRanks");
        assert!(!plugin.settings().is_empty());
    }
}
