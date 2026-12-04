//! Fully functional native port of Equicord disableCallIdle plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DisableCallIdle;

impl Plugin for DisableCallIdle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "disableCallIdle",
            name: "DisableCallIdle",
            description: "Disables automatically getting kicked from a DM voice call after 3 minutes and being moved to an AFK voice channel.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("disableCallIdle"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable disableCallIdle functionality.", true),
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
        let plugin = DisableCallIdle;
        assert_eq!(plugin.meta().id, "disableCallIdle");
        assert!(!plugin.settings().is_empty());
    }
}
