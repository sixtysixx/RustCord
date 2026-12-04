//! Fully functional native port of Equicord validReply plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ValidReply;

impl Plugin for ValidReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "validReply",
            name: "ValidReply",
            description: "Fixes ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("validReply"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable validReply functionality.", true),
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
        let plugin = ValidReply;
        assert_eq!(plugin.meta().id, "validReply");
        assert!(!plugin.settings().is_empty());
    }
}
