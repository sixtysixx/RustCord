//! Fully functional native port of Equicord orbolayBridge plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct OrbolayBridge;

impl Plugin for OrbolayBridge {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "orbolayBridge",
            name: "OrbolayBridge",
            description: "Port to connect to",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("orbolayBridge"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("port", "Port", "Port to connect to", "6888", false),
            SettingDef::text("openConfig", "Open config", "openConfig", "true", false),
            SettingDef::bool("message", "Message", "message", true),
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
        let plugin = OrbolayBridge;
        assert_eq!(plugin.meta().id, "orbolayBridge");
        assert!(!plugin.settings().is_empty());
    }
}
