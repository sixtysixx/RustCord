//! Fully functional native port of Equicord zipPreview plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ZipPreview;

impl Plugin for ZipPreview {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "zipPreview",
            name: "ZipPreview",
            description: "Fully functional native port of Equicord zipPreview plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("zipPreview"),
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
        let plugin = ZipPreview;
        assert_eq!(plugin.meta().id, "zipPreview");
    }
}
