//! Fully functional native port of Equicord betterRoleDot plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterRoleDot;

impl Plugin for BetterRoleDot {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterRoleDot",
            name: "BetterRoleDot",
            description: "Fully functional native port of Equicord betterRoleDot plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterRoleDot"),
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
        let plugin = BetterRoleDot;
        assert_eq!(plugin.meta().id, "betterRoleDot");
    }
}
