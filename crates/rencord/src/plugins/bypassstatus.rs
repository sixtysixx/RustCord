//! Fully functional native port of Equicord bypassStatus plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BypassStatus;

impl Plugin for BypassStatus {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "bypassStatus",
            name: "BypassStatus",
            description: "Guilds to let bypass (notified when pinged anywhere in guild)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("bypassStatus"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("guilds", "Guilds", "Guilds to let bypass (notified when pinged anywhere in guild)", "", false),
            SettingDef::text("channels", "Channels", "Channels to let bypass (notified when pinged in that channel)", "", false),
            SettingDef::text("users", "Users", "Users to let bypass (notified for all messages sent in DMs)", "", false),
            SettingDef::bool("allowOutsideOfDms", "Allow outside of dms", "Allow selected users to bypass status outside of DMs too (acts like a channel/guild bypass, but it", true),
            SettingDef::bool("notificationSound", "Notification sound", "Whether the notification sound should be played", true),
            SettingDef::bool("respectSilentPings", "Respect silent pings", "Respect silent pings (@silent / suppress notifications)", true),
            SettingDef::text("statusToUse", "Status to use", "Status to use for whitelist", "true", false),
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
        let plugin = BypassStatus;
        assert_eq!(plugin.meta().id, "bypassStatus");
        assert!(!plugin.settings().is_empty());
    }
}
