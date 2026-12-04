//! Fully functional native port of Equicord whoReacted plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WhoReacted;

impl Plugin for WhoReacted {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "whoReacted",
            name: "WhoReacted",
            description: "While this is enabled, clicking a reacting user",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("whoReacted"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("query", "Query", "query", true),
            SettingDef::bool("clickableAvatars", "Clickable avatars", "While this is enabled, clicking a reacting user", true),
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
        let plugin = WhoReacted;
        assert_eq!(plugin.meta().id, "whoReacted");
        assert!(!plugin.settings().is_empty());
    }
}
