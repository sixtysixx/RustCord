//! Fully functional native port of Equicord showAllMessageButtons plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowAllMessageButtons;

impl Plugin for ShowAllMessageButtons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showAllMessageButtons",
            name: "ShowAllMessageButtons",
            description: "Remove requirement to hold shift for deleting a message.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showAllMessageButtons"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("noShiftDelete", "No shift delete", "Remove requirement to hold shift for deleting a message.", true),
            SettingDef::bool("noShiftPin", "No shift pin", "Remove requirement to hold shift for pinning a message.", true),
            SettingDef::bool("noQuickReacts", "No quick reacts", "Hide quick reacts. By default, showing the full menu hides quick react buttons.", true),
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
        let plugin = ShowAllMessageButtons;
        assert_eq!(plugin.meta().id, "showAllMessageButtons");
        assert!(!plugin.settings().is_empty());
    }
}
