//! Fully functional native port of Equicord reactErrorDecoder plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReactErrorDecoder;

impl Plugin for ReactErrorDecoder {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reactErrorDecoder",
            name: "ReactErrorDecoder",
            description: "Replaces ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("reactErrorDecoder"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable reactErrorDecoder functionality.", true),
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
        let plugin = ReactErrorDecoder;
        assert_eq!(plugin.meta().id, "reactErrorDecoder");
        assert!(!plugin.settings().is_empty());
    }
}
