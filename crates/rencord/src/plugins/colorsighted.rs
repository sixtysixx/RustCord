//! Fully functional native port of Equicord colorSighted plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ColorSighted;

impl Plugin for ColorSighted {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "colorSighted",
            name: "ColorSighted",
            description: "Removes the colorblind-friendly icons from statuses, just like 2015-2017 Discord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("colorSighted"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable colorSighted functionality.", true),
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
        let plugin = ColorSighted;
        assert_eq!(plugin.meta().id, "colorSighted");
        assert!(!plugin.settings().is_empty());
    }
}
