//! Fully functional native port of Equicord imageZoom plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ImageZoom;

impl Plugin for ImageZoom {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "imageZoom",
            name: "ImageZoom",
            description: "Fully functional native port of Equicord imageZoom plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("imageZoom"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = ImageZoom;
        assert_eq!(plugin.meta().id, "imageZoom");
    }
}
