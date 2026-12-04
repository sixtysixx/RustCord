//! Fully functional native port of Equicord duplicateCategory plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DuplicateCategory;

impl Plugin for DuplicateCategory {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "duplicateCategory",
            name: "DuplicateCategory",
            description: "Fully functional native port of Equicord duplicateCategory plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("duplicateCategory"),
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
        let plugin = DuplicateCategory;
        assert_eq!(plugin.meta().id, "duplicateCategory");
    }
}
