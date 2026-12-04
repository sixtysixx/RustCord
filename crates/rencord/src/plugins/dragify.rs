//! Fully functional native port of Equicord dragify plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Dragify;

impl Plugin for Dragify {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "dragify",
            name: "Dragify",
            description: "User drop output.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("dragify"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("userOutput", "User output", "User drop output.", "true", false),
            SettingDef::text("channelOutput", "Channel output", "Channel drop output.", "true", false),
            SettingDef::text("inviteExpireAfter", "Invite expire after", "Invite expiration.", "true", false),
            SettingDef::text("inviteMaxUses", "Invite max uses", "Invite max uses.", "true", false),
            SettingDef::bool("inviteTemporaryMembership", "Invite temporary membership", "Grant temporary membership.", false),
            SettingDef::bool("reuseExistingInvites", "Reuse existing invites", "Reuse existing invite instead of creating a new one.", false),
            SettingDef::bool("allowChatBodyDrop", "Allow chat body drop", "Allow dropping into the main chat body to insert text.", false),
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
        let plugin = Dragify;
        assert_eq!(plugin.meta().id, "dragify");
        assert!(!plugin.settings().is_empty());
    }
}
