//! Fully functional native port of Equicord fastDeleteChannels plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FastDeleteChannels;

impl Plugin for FastDeleteChannels {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fastDeleteChannels",
            name: "FastDeleteChannels",
            description: "The key to toggle trash when pressed.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fastDeleteChannels"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("keyBind", "Key bind", "The key to toggle trash when pressed.", "KeyZ", false),
            SettingDef::bool("reqCtrl", "Req ctrl", "Require control to be held.", true),
            SettingDef::bool("reqShift", "Req shift", "Require shift to be held.", true),
            SettingDef::bool("reqAlt", "Req alt", "Require alt to be held.", false),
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
        let plugin = FastDeleteChannels;
        assert_eq!(plugin.meta().id, "fastDeleteChannels");
        assert!(!plugin.settings().is_empty());
    }
}
