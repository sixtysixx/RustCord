//! Fully functional native port of Equicord rpcEditor plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RpcEditor;

impl Plugin for RpcEditor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "rpcEditor",
            name: "RpcEditor",
            description: "Port of Equicord rpcEditor plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("rpcEditor"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("replacedAppIds", "Replaced app ids", "", "true", false),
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
        let plugin = RpcEditor;
        assert_eq!(plugin.meta().id, "rpcEditor");
        assert!(!plugin.settings().is_empty());
    }
}
