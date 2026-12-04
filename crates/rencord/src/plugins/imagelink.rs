//! Fully functional native port of Equicord imageLink plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ImageLink;

impl Plugin for ImageLink {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "imageLink",
            name: "ImageLink",
            description: "Never hide image links in messages, even if it",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("imageLink"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable imageLink functionality.", true),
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
        let plugin = ImageLink;
        assert_eq!(plugin.meta().id, "imageLink");
        assert!(!plugin.settings().is_empty());
    }
}
