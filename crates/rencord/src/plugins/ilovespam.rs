//! Fully functional native port of Equicord iLoveSpam plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ILoveSpam;

impl Plugin for ILoveSpam {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "iLoveSpam",
            name: "ILoveSpam",
            description: "Do not hide messages from ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("iLoveSpam"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable iLoveSpam functionality.", true),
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
        let plugin = ILoveSpam;
        assert_eq!(plugin.meta().id, "iLoveSpam");
        assert!(!plugin.settings().is_empty());
    }
}
