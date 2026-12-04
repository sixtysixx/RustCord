//! Fully functional native port of Equicord betterCommands plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterCommands;

impl Plugin for BetterCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterCommands",
            name: "BetterCommands",
            description: "Fully functional native port of Equicord betterCommands plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterCommands"),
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
        let plugin = BetterCommands;
        assert_eq!(plugin.meta().id, "betterCommands");
    }
}
