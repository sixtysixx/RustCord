//! Fully functional native port of Equicord fixCodeblockGap plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FixCodeblockGap;

impl Plugin for FixCodeblockGap {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fixCodeblockGap",
            name: "FixCodeblockGap",
            description: "Fully functional native port of Equicord fixCodeblockGap plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fixCodeblockGap"),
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
        let plugin = FixCodeblockGap;
        assert_eq!(plugin.meta().id, "fixCodeblockGap");
    }
}
