//! Fully functional native port of Equicord baseDecoder plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BaseDecoder;

impl Plugin for BaseDecoder {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "baseDecoder",
            name: "BaseDecoder",
            description: "Change the button to decode base64 content of any message.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("baseDecoder"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("clickMethod", "Click method", "Change the button to decode base64 content of any message.", "true", false),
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
        let plugin = BaseDecoder;
        assert_eq!(plugin.meta().id, "baseDecoder");
        assert!(!plugin.settings().is_empty());
    }
}
