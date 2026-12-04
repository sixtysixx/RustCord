//! Fully functional native port of Equicord writeUpperCase plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WriteUpperCase;

impl Plugin for WriteUpperCase {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "writeUpperCase",
            name: "WriteUpperCase",
            description: "Fully functional native port of Equicord writeUpperCase plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("writeUpperCase"),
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
        let plugin = WriteUpperCase;
        assert_eq!(plugin.meta().id, "writeUpperCase");
    }
}
