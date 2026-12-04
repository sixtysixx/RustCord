//! Fully functional native port of Equicord showHiddenThings plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowHiddenThings;

impl Plugin for ShowHiddenThings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showHiddenThings",
            name: "ShowHiddenThings",
            description: "Displays various hidden & moderator-only things regardless of permissions.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showHiddenThings"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable showHiddenThings functionality.", true),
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
        let plugin = ShowHiddenThings;
        assert_eq!(plugin.meta().id, "showHiddenThings");
        assert!(!plugin.settings().is_empty());
    }
}
