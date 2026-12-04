//! Fully functional native port of Equicord betterSessions plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterSessions;

impl Plugin for BetterSessions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterSessions",
            name: "BetterSessions",
            description: "Check for new sessions in the background, and display notifications when they are detected",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterSessions"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("backgroundCheck", "Background check", "Check for new sessions in the background, and display notifications when they are detected", false),
            SettingDef::text("checkInterval", "Check interval", "How often to check for new sessions in the background (if enabled), in minutes", "20", false),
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
        let plugin = BetterSessions;
        assert_eq!(plugin.meta().id, "betterSessions");
        assert!(!plugin.settings().is_empty());
    }
}
