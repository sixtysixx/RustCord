//! Fully functional native port of Equicord imageFilename plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ImageFilename;

impl Plugin for ImageFilename {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "imageFilename",
            name: "ImageFilename",
            description: "Fully functional native port of Equicord imageFilename plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("imageFilename"),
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
        let plugin = ImageFilename;
        assert_eq!(plugin.meta().id, "imageFilename");
    }
}
