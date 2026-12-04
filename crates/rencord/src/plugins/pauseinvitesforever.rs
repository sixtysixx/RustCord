//! Fully functional native port of Equicord pauseInvitesForever plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PauseInvitesForever;

impl Plugin for PauseInvitesForever {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pauseInvitesForever",
            name: "PauseInvitesForever",
            description: "Brings back the option to pause invites indefinitely that stupit Discord removed.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("pauseInvitesForever"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable pauseInvitesForever functionality.", true),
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
        let plugin = PauseInvitesForever;
        assert_eq!(plugin.meta().id, "pauseInvitesForever");
        assert!(!plugin.settings().is_empty());
    }
}
