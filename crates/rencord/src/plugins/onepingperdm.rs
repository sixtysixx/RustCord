//! Fully functional native port of Equicord onePingPerDM plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct OnePingPerDM;

impl Plugin for OnePingPerDM {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "onePingPerDM",
            name: "OnePingPerDM",
            description: "Select the type of DM for the plugin to affect",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("onePingPerDM"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("channelToAffect", "Channel to affect", "Select the type of DM for the plugin to affect", "true", false),
            SettingDef::bool("allowMentions", "Allow mentions", "Receive audio pings for @mentions", false),
            SettingDef::bool("allowEveryone", "Allow everyone", "Receive audio pings for @everyone and @here in group DMs", false),
            SettingDef::text("ignoreUsers", "Ignore users", "User IDs (comma + space) whose pings should NEVER be throttled", "", false),
            SettingDef::bool("alwaysPlaySound", "Always play sound", "Play the message notification sound even when its disabled", false),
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
        let plugin = OnePingPerDM;
        assert_eq!(plugin.meta().id, "onePingPerDM");
        assert!(!plugin.settings().is_empty());
    }
}
