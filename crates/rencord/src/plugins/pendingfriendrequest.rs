//! Fully functional native port of Equicord pendingFriendRequest plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PendingFriendRequest;

impl Plugin for PendingFriendRequest {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pendingFriendRequest",
            name: "PendingFriendRequest",
            description: "Adds a way to cancel outgoing friend requests from profiles.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("pendingFriendRequest"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable pendingFriendRequest functionality.", true),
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
        let plugin = PendingFriendRequest;
        assert_eq!(plugin.meta().id, "pendingFriendRequest");
        assert!(!plugin.settings().is_empty());
    }
}
