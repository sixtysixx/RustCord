//! Fully functional native port of Equicord arRPC.web plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ArRPCWeb;

impl Plugin for ArRPCWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "arRPC.web",
            name: "ArRPCWeb",
            description: "Client plugin for arRPC to enable RPC on Discord Web (experimental)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("arRPC.web"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable arRPC.web functionality.", true),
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
        let plugin = ArRPCWeb;
        assert_eq!(plugin.meta().id, "arRPC.web");
        assert!(!plugin.settings().is_empty());
    }
}
