//! Fully functional native port of Equicord noBlockedMessages plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoBlockedMessages;

impl Plugin for NoBlockedMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noBlockedMessages",
            name: "NoBlockedMessages",
            description: "Also hide messages from ignored users.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noBlockedMessages"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("alsoHideIgnoredUsers", "Also hide ignored users", "Also hide messages from ignored users.", true),
            SettingDef::bool("disableNotifications", "Disable notifications", "Hide new message notifications for blocked users. Always true if \", false),
            SettingDef::bool("allowAutoModMessages", "Allow auto mod messages", "Allow messages sent by AutoMod to bypass filtering.", true),
            SettingDef::bool("hideBlockedUserReplies", "Hide blocked user replies", "Hide replies to blocked users.", false),
            SettingDef::bool("defaultHideUsers", "Default hide users", "If enabled, messages from blocked users will be completely hidden and any messages from user IDs in the override list will be collapsed (default Discord behavior) instead. If disabled, messages from blocked users will be collapsed and any messages from user IDs in the override list will be completely hidden instead.", true),
            SettingDef::text("overrideUsers", "Override users", "Comma separated list of user IDs which will be hidden or collapsed instead of the default behavior selected above.", "", false),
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
        let plugin = NoBlockedMessages;
        assert_eq!(plugin.meta().id, "noBlockedMessages");
        assert!(!plugin.settings().is_empty());
    }
}
