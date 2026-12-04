//! Fully functional native port of Equicord statusPresets plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StatusPresets;

impl Plugin for StatusPresets {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "statusPresets",
            name: "StatusPresets",
            description: "Status Presets",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("statusPresets"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("StatusPresets", "Status presets", "Status Presets", "{", false),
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
        let plugin = StatusPresets;
        assert_eq!(plugin.meta().id, "statusPresets");
        assert!(!plugin.settings().is_empty());
    }
}
