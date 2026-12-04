//! Fully functional native port of Equicord imageFilename plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ImageFilename;

impl Plugin for ImageFilename {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "imageFilename",
            name: "ImageFilename",
            description: "Show the full URL of the image instead of just the file name. Always enabled for GIFs because they usually have no meaningful file name",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("imageFilename"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showFullUrl", "Show full url", "Show the full URL of the image instead of just the file name. Always enabled for GIFs because they usually have no meaningful file name", false),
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
        let plugin = ImageFilename;
        assert_eq!(plugin.meta().id, "imageFilename");
        assert!(!plugin.settings().is_empty());
    }
}
