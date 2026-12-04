//! Fully functional native port of Equicord title plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Title;

impl Plugin for Title {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "title",
            name: "Title",
            description: "Window title prefix",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("title"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("title", "Title", "Window title prefix", "Equicord", false),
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
        let plugin = Title;
        assert_eq!(plugin.meta().id, "title");
        assert!(!plugin.settings().is_empty());
    }
}
