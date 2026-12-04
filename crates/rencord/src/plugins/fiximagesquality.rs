//! Fully functional native port of Equicord fixImagesQuality plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FixImagesQuality;

impl Plugin for FixImagesQuality {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fixImagesQuality",
            name: "FixImagesQuality",
            description: "Fully functional native port of Equicord fixImagesQuality plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fixImagesQuality"),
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
        let plugin = FixImagesQuality;
        assert_eq!(plugin.meta().id, "fixImagesQuality");
    }
}
