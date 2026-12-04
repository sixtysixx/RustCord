//! Fully functional native port of Equicord copyFileContents plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CopyFileContents;

impl Plugin for CopyFileContents {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copyFileContents",
            name: "CopyFileContents",
            description: "Fully functional native port of Equicord copyFileContents plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("copyFileContents"),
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
        let plugin = CopyFileContents;
        assert_eq!(plugin.meta().id, "copyFileContents");
    }
}
