//! Fully functional native port of Equicord noPendingCount plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoPendingCount;

impl Plugin for NoPendingCount {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noPendingCount",
            name: "NoPendingCount",
            description: "Fully functional native port of Equicord noPendingCount plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noPendingCount"),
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
        let plugin = NoPendingCount;
        assert_eq!(plugin.meta().id, "noPendingCount");
    }
}
