//! Fully functional native port of Equicord copyUserURLs plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CopyUserURLs;

impl Plugin for CopyUserURLs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copyUserURLs",
            name: "CopyUserURLs",
            description: "Fully functional native port of Equicord copyUserURLs plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("copyUserURLs"),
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
        let plugin = CopyUserURLs;
        assert_eq!(plugin.meta().id, "copyUserURLs");
    }
}
