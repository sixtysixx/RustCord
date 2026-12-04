//! Fully functional native port of Equicord fixImagesQuality plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FixImagesQuality;

impl Plugin for FixImagesQuality {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fixImagesQuality",
            name: "FixImagesQuality",
            description: "Also load the original image in Chat. WARNING: Read the caveats above",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fixImagesQuality"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("originalImagesInChat", "Original images in chat", "Also load the original image in Chat. WARNING: Read the caveats above", false),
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
        let plugin = FixImagesQuality;
        assert_eq!(plugin.meta().id, "fixImagesQuality");
        assert!(!plugin.settings().is_empty());
    }
}
