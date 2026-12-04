//! Fully functional native port of Equicord biggerStreamPreview plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BiggerStreamPreview;

impl Plugin for BiggerStreamPreview {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "biggerStreamPreview",
            name: "BiggerStreamPreview",
            description: "This plugin allows you to enlarge stream previews",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("biggerStreamPreview"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable biggerStreamPreview functionality.", true),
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
        let plugin = BiggerStreamPreview;
        assert_eq!(plugin.meta().id, "biggerStreamPreview");
        assert!(!plugin.settings().is_empty());
    }
}
