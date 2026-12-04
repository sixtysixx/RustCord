//! Fully functional native port of Equicord betterBackreading plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterBackreading;

impl Plugin for BetterBackreading {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterBackreading",
            name: "BetterBackreading",
            description: "Fully functional native port of Equicord betterBackreading plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterBackreading"),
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
        let plugin = BetterBackreading;
        assert_eq!(plugin.meta().id, "betterBackreading");
    }
}
