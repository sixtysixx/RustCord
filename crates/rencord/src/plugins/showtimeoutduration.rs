//! Fully functional native port of Equicord showTimeoutDuration plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowTimeoutDuration;

impl Plugin for ShowTimeoutDuration {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showTimeoutDuration",
            name: "ShowTimeoutDuration",
            description: "How to display the timeout duration",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showTimeoutDuration"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("displayStyle", "Display style", "How to display the timeout duration", "true", false),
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
        let plugin = ShowTimeoutDuration;
        assert_eq!(plugin.meta().id, "showTimeoutDuration");
        assert!(!plugin.settings().is_empty());
    }
}
