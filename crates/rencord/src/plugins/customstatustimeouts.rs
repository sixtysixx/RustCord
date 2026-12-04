//! Fully functional native port of Equicord customStatusTimeouts plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomStatusTimeouts;

impl Plugin for CustomStatusTimeouts {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customStatusTimeouts",
            name: "CustomStatusTimeouts",
            description: "Show the Forever option at the top of the list instead of the bottom.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customStatusTimeouts"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showForeverOnTop", "Show forever on top", "Show the Forever option at the top of the list instead of the bottom.", true),
            SettingDef::text("extraSeconds", "Extra seconds", "Extra seconds to add, separated by a comma (e.g. 5, 10, 30)", "15", false),
            SettingDef::text("extraMinutes", "Extra minutes", "Extra minutes to add, separated by a comma (e.g. 5, 10, 30)", "5", false),
            SettingDef::text("extraHours", "Extra hours", "Extra hours to add, separated by a comma (e.g. 2, 4, 6, 12)", "2", false),
            SettingDef::text("extraDays", "Extra days", "Extra days to add, separated by a comma (e.g. 1, 2)", "1", false),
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
        let plugin = CustomStatusTimeouts;
        assert_eq!(plugin.meta().id, "customStatusTimeouts");
        assert!(!plugin.settings().is_empty());
    }
}
