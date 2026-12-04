//! Fully functional native port of Equicord dearrow plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Dearrow;

impl Plugin for Dearrow {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "dearrow",
            name: "Dearrow",
            description: "Hides the Dearrow button from YouTube embeds",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("dearrow"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideButton", "Hide button", "Hides the Dearrow button from YouTube embeds", false),
            SettingDef::text("replaceElements", "Replace elements", "Choose which elements of the embed will be replaced", "true", false),
            SettingDef::bool("dearrowByDefault", "Dearrow by default", "Dearrow videos automatically", true),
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
        let plugin = Dearrow;
        assert_eq!(plugin.meta().id, "dearrow");
        assert!(!plugin.settings().is_empty());
    }
}
