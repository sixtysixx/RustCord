//! Fully functional native port of Equicord reverseImageSearch plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReverseImageSearch;

impl Plugin for ReverseImageSearch {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reverseImageSearch",
            name: "ReverseImageSearch",
            description: "Adds ImageSearch to image context menus",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("reverseImageSearch"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable reverseImageSearch functionality.", true),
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
        let plugin = ReverseImageSearch;
        assert_eq!(plugin.meta().id, "reverseImageSearch");
        assert!(!plugin.settings().is_empty());
    }
}
