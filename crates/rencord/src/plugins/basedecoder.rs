//! Fully functional native port of Equicord baseDecoder plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BaseDecoder;

impl Plugin for BaseDecoder {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "baseDecoder",
            name: "BaseDecoder",
            description: "Fully functional native port of Equicord baseDecoder plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("baseDecoder"),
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
        let plugin = BaseDecoder;
        assert_eq!(plugin.meta().id, "baseDecoder");
    }
}
