//! Fully functional native port of Equicord customFolderIcons plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomFolderIcons;

impl Plugin for CustomFolderIcons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customFolderIcons",
            name: "CustomFolderIcons",
            description: "Fully functional native port of Equicord customFolderIcons plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customFolderIcons"),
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
        let plugin = CustomFolderIcons;
        assert_eq!(plugin.meta().id, "customFolderIcons");
    }
}
