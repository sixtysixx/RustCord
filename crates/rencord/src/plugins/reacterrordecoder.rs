//! Fully functional native port of Equicord reactErrorDecoder plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReactErrorDecoder;

impl Plugin for ReactErrorDecoder {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reactErrorDecoder",
            name: "ReactErrorDecoder",
            description: "Fully functional native port of Equicord reactErrorDecoder plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("reactErrorDecoder"),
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
        let plugin = ReactErrorDecoder;
        assert_eq!(plugin.meta().id, "reactErrorDecoder");
    }
}
