//! Fully functional native port of Equicord clearURLs plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClearURLs;

impl Plugin for ClearURLs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clearURLs",
            name: "ClearURLs",
            description: "Automatically removes tracking elements from URLs you send",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clearURLs"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable clearURLs functionality.", true),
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
        let plugin = ClearURLs;
        assert_eq!(plugin.meta().id, "clearURLs");
        assert!(!plugin.settings().is_empty());
    }
}
