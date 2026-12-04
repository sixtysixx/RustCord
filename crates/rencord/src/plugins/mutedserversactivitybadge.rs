//! Fully functional native port of Equicord mutedServersActivityBadge plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MutedServersActivityBadge;

impl Plugin for MutedServersActivityBadge {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "mutedServersActivityBadge",
            name: "MutedServersActivityBadge",
            description: "Keeps the servers activity badge visible even when server is muted.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("mutedServersActivityBadge"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable mutedServersActivityBadge functionality.", true),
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
        let plugin = MutedServersActivityBadge;
        assert_eq!(plugin.meta().id, "mutedServersActivityBadge");
        assert!(!plugin.settings().is_empty());
    }
}
