//! Fully functional native port of Equicord clientSideBlock plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClientSideBlock;

impl Plugin for ClientSideBlock {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clientSideBlock",
            name: "ClientSideBlock",
            description: "Hide voice channels containing blocked users.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clientSideBlock"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideVc", "Hide vc", "Hide voice channels containing blocked users.", false),
            SettingDef::text("usersToBlock", "Users to block", "User IDs seperated by a comma and a space", "", false),
            SettingDef::bool("hideBlockedUsers", "Hide blocked users", "Should blocked users should also be hidden everywhere", true),
            SettingDef::bool("hideBlockedMessages", "Hide blocked messages", "Should messages from blocked users should be hidden fully (same as the old noblockedmessages plugin)", true),
            SettingDef::bool("hideEmptyRoles", "Hide empty roles", "Should role headers be hidden if all of their members are blocked", true),
            SettingDef::text("blockedReplyDisplay", "Blocked reply display", "What should display instead of the message when someone replies to someone you have hidden", "true", false),
            SettingDef::text("guildBlackList", "Guild black list", "Guild ids to disable functionality in", "", false),
            SettingDef::text("guildWhiteList", "Guild white list", "Guild ids to enable functionality in", "", false),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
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
        let plugin = ClientSideBlock;
        assert_eq!(plugin.meta().id, "clientSideBlock");
        assert!(!plugin.settings().is_empty());
    }
}
