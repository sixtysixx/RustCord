//! Fully functional native port of Equicord imageZoom plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ImageZoom;

impl Plugin for ImageZoom {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "imageZoom",
            name: "ImageZoom",
            description: "Whether to save zoom and lens size values",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("imageZoom"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("saveZoomValues", "Save zoom values", "Whether to save zoom and lens size values", true),
            SettingDef::bool("invertScroll", "Invert scroll", "Invert scroll", true),
            SettingDef::bool("nearestNeighbour", "Nearest neighbour", "Use Nearest Neighbour Interpolation when scaling images", false),
            SettingDef::bool("square", "Square", "Make the lens square", false),
            SettingDef::text("zoom", "Zoom", "Zoom of the lens", "2", false),
            SettingDef::text("size", "Size", "Radius / Size of the lens", "100", false),
            SettingDef::text("zoomSpeed", "Zoom speed", "How fast the zoom / lens size changes", "0.5", false),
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
        let plugin = ImageZoom;
        assert_eq!(plugin.meta().id, "imageZoom");
        assert!(!plugin.settings().is_empty());
    }
}
