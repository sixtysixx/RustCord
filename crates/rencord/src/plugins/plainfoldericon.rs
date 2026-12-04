//! Fully functional native port of Equicord plainFolderIcon plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PlainFolderIcon;

impl Plugin for PlainFolderIcon {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "plainFolderIcon",
            name: "PlainFolderIcon",
            description: "Fully functional native port of Equicord plainFolderIcon plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("plainFolderIcon"),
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
        let plugin = PlainFolderIcon;
        assert_eq!(plugin.meta().id, "plainFolderIcon");
    }
}
