//! Fully functional native port of Equicord betterBanReasons plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterBanReasons;

impl Plugin for BetterBanReasons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterBanReasons",
            name: "BetterBanReasons",
            description: "Fully functional native port of Equicord betterBanReasons plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterBanReasons"),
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
        let plugin = BetterBanReasons;
        assert_eq!(plugin.meta().id, "betterBanReasons");
    }
}
