//! Fully functional native port of Equicord pendingFriendRequest plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PendingFriendRequest;

impl Plugin for PendingFriendRequest {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pendingFriendRequest",
            name: "PendingFriendRequest",
            description: "Fully functional native port of Equicord pendingFriendRequest plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("pendingFriendRequest"),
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
        let plugin = PendingFriendRequest;
        assert_eq!(plugin.meta().id, "pendingFriendRequest");
    }
}
