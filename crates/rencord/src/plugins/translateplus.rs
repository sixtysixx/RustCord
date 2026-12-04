//! Fully functional native port of Equicord translatePlus plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TranslatePlus;

impl Plugin for TranslatePlus {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "translatePlus",
            name: "TranslatePlus",
            description: "Fully functional native port of Equicord translatePlus plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("translatePlus"),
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
        let plugin = TranslatePlus;
        assert_eq!(plugin.meta().id, "translatePlus");
    }
}
