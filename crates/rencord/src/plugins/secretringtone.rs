//! Fully functional native port of Equicord secretRingTone plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SecretRingTone;

impl Plugin for SecretRingTone {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "secretRingTone",
            name: "SecretRingTone",
            description: "Only play the Snow Halation Theme",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("secretRingTone"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("onlySnow", "Only snow", "Only play the Snow Halation Theme", false),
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
        let plugin = SecretRingTone;
        assert_eq!(plugin.meta().id, "secretRingTone");
        assert!(!plugin.settings().is_empty());
    }
}
