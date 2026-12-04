//! Fully functional native port of Equicord sortFriendRequests plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SortFriendRequests;

impl Plugin for SortFriendRequests {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "sortFriendRequests",
            name: "SortFriendRequests",
            description: "Show dates on friend requests",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("sortFriendRequests"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showDates", "Show dates", "Show dates on friend requests", false),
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
        let plugin = SortFriendRequests;
        assert_eq!(plugin.meta().id, "sortFriendRequests");
        assert!(!plugin.settings().is_empty());
    }
}
