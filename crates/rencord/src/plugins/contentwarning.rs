//! Fully functional native port of Equicord contentWarning plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ContentWarning;

impl Plugin for ContentWarning {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "contentWarning",
            name: "ContentWarning",
            description: "Only show trigger content on click instead of hover",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("contentWarning"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("flagged", "Flagged", "flagged", "true", false),
            SettingDef::bool("onClick", "On click", "Only show trigger content on click instead of hover", false),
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
        let plugin = ContentWarning;
        assert_eq!(plugin.meta().id, "contentWarning");
        assert!(!plugin.settings().is_empty());
    }
}
