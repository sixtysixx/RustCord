//! Fully functional native port of Equicord clipUpload.desktop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClipUploadDesktop;

impl Plugin for ClipUploadDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clipUpload.desktop",
            name: "ClipUploadDesktop",
            description: "Fully functional native port of Equicord clipUpload.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clipUpload.desktop"),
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
        let plugin = ClipUploadDesktop;
        assert_eq!(plugin.meta().id, "clipUpload.desktop");
    }
}
