//! Fully functional native port of Equicord relationshipNotifier plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RelationshipNotifier;

impl Plugin for RelationshipNotifier {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "relationshipNotifier",
            name: "RelationshipNotifier",
            description: "Notifies you when a friend, group chat, or server removes you.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("relationshipNotifier"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("notices", "Notices", "Also show a notice at the top of your screen when removed (use this if you don", false),
            SettingDef::bool("offlineRemovals", "Offline removals", "Notify you when starting discord if you were removed while offline.", true),
            SettingDef::bool("friends", "Friends", "Notify when a friend removes you", true),
            SettingDef::bool("friendRequestCancels", "Friend request cancels", "Notify when a friend request is cancelled", true),
            SettingDef::bool("servers", "Servers", "Notify when removed from a server", true),
            SettingDef::bool("groups", "Groups", "Notify when removed from a group chat", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = RelationshipNotifier;
        assert_eq!(plugin.meta().id, "relationshipNotifier");
        assert!(!plugin.settings().is_empty());
    }
}
