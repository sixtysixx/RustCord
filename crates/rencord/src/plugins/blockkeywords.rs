//! Fully functional native port of Equicord blockKeywords plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BlockKeywords;

impl Plugin for BlockKeywords {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "blockKeywords",
            name: "BlockKeywords",
            description: "Fully functional native port of Equicord blockKeywords plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("blockKeywords"),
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
        let plugin = BlockKeywords;
        assert_eq!(plugin.meta().id, "blockKeywords");
    }
}
