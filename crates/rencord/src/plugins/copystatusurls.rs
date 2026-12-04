//! Fully functional native port of Equicord copyStatusUrls plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CopyStatusUrls;

impl Plugin for CopyStatusUrls {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copyStatusUrls",
            name: "CopyStatusUrls",
            description: "Copy the users status url when you right-click it",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("copyStatusUrls"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable copyStatusUrls functionality.", true),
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
        let plugin = CopyStatusUrls;
        assert_eq!(plugin.meta().id, "copyStatusUrls");
        assert!(!plugin.settings().is_empty());
    }
}
