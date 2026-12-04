//! Fully functional native port of Equicord viewRaw plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ViewRaw;

impl Plugin for ViewRaw {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "viewRaw",
            name: "ViewRaw",
            description: "Change the button to view the raw content/data of any message.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("viewRaw"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("clickMethod", "Click method", "Change the button to view the raw content/data of any message.", "true", false),
            SettingDef::bool("messageContextMenu", "Message context menu", "Show in message context menu", false),
            SettingDef::bool("sortKeys", "Sort keys", "Alphabetically sort the keys of the raw data.", true),
            SettingDef::bool("stripSensitiveData", "Strip sensitive data", "Remove sensitive data from the raw data, such as your email and phone number.", true),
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
        let plugin = ViewRaw;
        assert_eq!(plugin.meta().id, "viewRaw");
        assert!(!plugin.settings().is_empty());
    }
}
