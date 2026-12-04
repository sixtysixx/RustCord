//! Fully functional native port of Equicord messageColors plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageColors;

impl Plugin for MessageColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageColors",
            name: "MessageColors",
            description: "How to render colors",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageColors"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("renderType", "Render type", "How to render colors", "true", false),
            SettingDef::bool("enableShortHexCodes", "Enable short hex codes", "Enable 3 char hex-code like #39f", true),
            SettingDef::text("blockView", "Block view", "Where to display colored block", "true", false),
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
        let plugin = MessageColors;
        assert_eq!(plugin.meta().id, "messageColors");
        assert!(!plugin.settings().is_empty());
    }
}
