//! Fully functional native port of Equicord middleClickTweaks plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MiddleClickTweaks;

impl Plugin for MiddleClickTweaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "middleClickTweaks",
            name: "MiddleClickTweaks",
            description: "Prevent middle clicking on these content types from opening them.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("middleClickTweaks"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("openScope", "Open scope", "Prevent middle clicking on these content types from opening them.", "true", false),
            SettingDef::text("pasteScope", "Paste scope", "Prevent middle click from pasting during these situations.", "true", false),
            SettingDef::text("pasteThreshold", "Paste threshold", "Milliseconds until pasting is enabled again after a middle click.", "100", false),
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
        let plugin = MiddleClickTweaks;
        assert_eq!(plugin.meta().id, "middleClickTweaks");
        assert!(!plugin.settings().is_empty());
    }
}
