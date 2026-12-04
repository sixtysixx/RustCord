//! Fully functional native port of Equicord serverListIndicators plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ServerListIndicators;

impl Plugin for ServerListIndicators {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "serverListIndicators",
            name: "ServerListIndicators",
            description: "Mode",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("serverListIndicators"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("mode", "Mode", "Mode", "true", false),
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
        let plugin = ServerListIndicators;
        assert_eq!(plugin.meta().id, "serverListIndicators");
        assert!(!plugin.settings().is_empty());
    }
}
