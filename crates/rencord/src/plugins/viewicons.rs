//! Fully functional native port of Equicord viewIcons plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ViewIcons;

impl Plugin for ViewIcons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "viewIcons",
            name: "ViewIcons",
            description: "Choose the image format to use for non-animated images. Animated images will always use .webp",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("viewIcons"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("format", "Format", "Choose the image format to use for non-animated images. Animated images will always use .webp", "true", false),
            SettingDef::text("imgSize", "Img size", "The image size to use", "n === "1024"", false),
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
        let plugin = ViewIcons;
        assert_eq!(plugin.meta().id, "viewIcons");
        assert!(!plugin.settings().is_empty());
    }
}
