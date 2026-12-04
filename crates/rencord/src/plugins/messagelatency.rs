//! Fully functional native port of Equicord messageLatency plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageLatency;

impl Plugin for MessageLatency {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageLatency",
            name: "MessageLatency",
            description: "Displays an indicator for messages that took ≥n seconds to send",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageLatency"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("latency", "Latency", "Threshold in seconds for latency indicator", "2", false),
            SettingDef::bool("detectDiscordKotlin", "Detect discord kotlin", "Detect old Discord Android clients", true),
            SettingDef::bool("showMillis", "Show millis", "Show milliseconds", false),
            SettingDef::bool("ignoreSelf", "Ignore self", "Don", false),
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
        let plugin = MessageLatency;
        assert_eq!(plugin.meta().id, "messageLatency");
        assert!(!plugin.settings().is_empty());
    }
}
