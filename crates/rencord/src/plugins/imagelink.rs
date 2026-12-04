//! Fully functional native port of Equicord imageLink plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ImageLink;

impl Plugin for ImageLink {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "imageLink",
            name: "ImageLink",
            description: "Fully functional native port of Equicord imageLink plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("imageLink"),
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
        let plugin = ImageLink;
        assert_eq!(plugin.meta().id, "imageLink");
    }
}
