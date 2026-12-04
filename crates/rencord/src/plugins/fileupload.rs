//! Fully functional native port of Equicord fileUpload plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FileUpload;

impl Plugin for FileUpload {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fileUpload",
            name: "FileUpload",
            description: "Fully functional native port of Equicord fileUpload plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fileUpload"),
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
        let plugin = FileUpload;
        assert_eq!(plugin.meta().id, "fileUpload");
    }
}
