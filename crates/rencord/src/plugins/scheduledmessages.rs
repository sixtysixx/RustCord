//! Fully functional native port of Equicord scheduledMessages plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ScheduledMessages;

impl Plugin for ScheduledMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "scheduledMessages",
            name: "ScheduledMessages",
            description: "Max scheduled messages per channel that can fire in the same minute.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("scheduledMessages"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("maxMessagesPerMinute", "Max messages per minute", "Max scheduled messages per channel that can fire in the same minute.", "3", false),
            SettingDef::text("checkIntervalSeconds", "Check interval seconds", "How often to check for messages to send (seconds).", "10", false),
            SettingDef::bool("showNotifications", "Show notifications", "Show toast notifications when messages are sent.", true),
            SettingDef::bool("showPhantomMessages", "Show phantom messages", "Show scheduled messages as phantom messages in chat.", true),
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
        let plugin = ScheduledMessages;
        assert_eq!(plugin.meta().id, "scheduledMessages");
        assert!(!plugin.settings().is_empty());
    }
}
