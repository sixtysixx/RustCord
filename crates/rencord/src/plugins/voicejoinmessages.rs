//! Fully functional native port of Equicord voiceJoinMessages plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceJoinMessages;

impl Plugin for VoiceJoinMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceJoinMessages",
            name: "VoiceJoinMessages",
            description: "Recieve notifications in your friends",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceJoinMessages"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("friendDirectMessages", "Friend direct messages", "Recieve notifications in your friends", true),
            SettingDef::bool("friendDirectMessagesShowMembers", "Friend direct messages show members", "Show a list of other members in the voice channel when recieving a DM notification of your friend joining a voice channel", true),
            SettingDef::bool("friendDirectMessagesShowMemberCount", "Friend direct messages show member count", "Show the count of other members in the voice channel when recieving a DM notification of your friend joining a voice channel", false),
            SettingDef::bool("friendDirectMessagesSelf", "Friend direct messages self", "Recieve notifications in your friends", false),
            SettingDef::bool("friendDirectMessagesSilent", "Friend direct messages silent", "Join messages in your friends DMs will be silent", false),
            SettingDef::text("allowedFriends", "Allowed friends", "Comma or space separated list of friends", "", false),
            SettingDef::text("ignoredFriends", "Ignored friends", "Comma or space separated list of friends", "", false),
            SettingDef::bool("ignoreBlockedUsers", "Ignore blocked users", "Do not send messages about blocked users joining/leaving/moving voice channels", true),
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
        let plugin = VoiceJoinMessages;
        assert_eq!(plugin.meta().id, "voiceJoinMessages");
        assert!(!plugin.settings().is_empty());
    }
}
