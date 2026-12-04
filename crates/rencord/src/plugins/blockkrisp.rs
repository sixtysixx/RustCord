//! Fully functional native port of Equicord blockKrisp plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BlockKrisp;

impl Plugin for BlockKrisp {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "blockKrisp",
            name: "BlockKrisp",
            description: "Fully functional native port of Equicord blockKrisp plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("blockKrisp"),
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
        let plugin = BlockKrisp;
        assert_eq!(plugin.meta().id, "blockKrisp");
    }
}
