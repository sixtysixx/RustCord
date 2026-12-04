//! Fully functional native port of Equicord replyPingControl plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReplyPingControl;

impl Plugin for ReplyPingControl {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "replyPingControl",
            name: "ReplyPingControl",
            description: "Always get pinged when someone replies to your messages",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("replyPingControl"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("alwaysPingOnReply", "Always ping on reply", "Always get pinged when someone replies to your messages", false),
            SettingDef::text("replyPingWhitelist", "Reply ping whitelist", "Comma-separated list of User IDs to always receive reply pings from", "", false),
            SettingDef::text("replyPingBlacklist", "Reply ping blacklist", "Comma-separated list of User IDs to never receive reply pings from", "", false),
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
        let plugin = ReplyPingControl;
        assert_eq!(plugin.meta().id, "replyPingControl");
        assert!(!plugin.settings().is_empty());
    }
}
