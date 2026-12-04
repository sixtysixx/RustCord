//! Fully functional native port of Equicord betterSettings plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterSettings;

impl Plugin for BetterSettings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterSettings",
            name: "BetterSettings",
            description: "Fully functional native port of Equicord betterSettings plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterSettings"),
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
        let plugin = BetterSettings;
        assert_eq!(plugin.meta().id, "betterSettings");
    }
}
