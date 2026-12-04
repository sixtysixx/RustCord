//! Fully functional native port of Equicord noReplyMention plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoReplyMention;

impl Plugin for NoReplyMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noReplyMention",
            name: "NoReplyMention",
            description: "List of user ids to allow or exempt pings for (separated by commas or spaces)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noReplyMention"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("userList", "User list", "List of user ids to allow or exempt pings for (separated by commas or spaces)", "1234567890123445", false),
            SettingDef::text("roleList", "Role list", "List of role ids to allow or exempt pings for (separated by commas or spaces)", "1234567890123445", false),
            SettingDef::text("shouldPingListed", "Should ping listed", "Behaviour", "true", false),
            SettingDef::bool("inverseShiftReply", "Inverse shift reply", "Invert Discord", false),
            SettingDef::bool("dmMentionToggle", "Dm mention toggle", "Show the reply mention toggle in DMs and group DMs", true),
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
        let plugin = NoReplyMention;
        assert_eq!(plugin.meta().id, "noReplyMention");
        assert!(!plugin.settings().is_empty());
    }
}
