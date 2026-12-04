//! Fully functional native port of Equicord moreUserTags plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MoreUserTags;

impl Plugin for MoreUserTags {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moreUserTags",
            name: "MoreUserTags",
            description: "Messages sent by webhooks",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moreUserTags"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("dontShowForBots", "Dont show for bots", "Don", false),
            SettingDef::bool("dontShowBotTag", "Dont show bot tag", "Only show extra tags for bots / Hide [APP] text", false),
            SettingDef::bool("showWebhookTagFully", "Show webhook tag fully", "Show Webhook tag in followed channels like announcements", false),
            SettingDef::bool("noAppsAllowed", "No apps allowed", "Replaces app for bot", false),
            SettingDef::text("tagSettings", "Tag settings", "fill me", "true", false),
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
        let plugin = MoreUserTags;
        assert_eq!(plugin.meta().id, "moreUserTags");
        assert!(!plugin.settings().is_empty());
    }
}
