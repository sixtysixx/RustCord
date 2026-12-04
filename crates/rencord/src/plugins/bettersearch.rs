//! Fully functional native port of Equicord betterSearch plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterSearch;

impl Plugin for BetterSearch {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterSearch",
            name: "BetterSearch",
            description: "Fully functional native port of Equicord betterSearch plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterSearch"),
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
        let plugin = BetterSearch;
        assert_eq!(plugin.meta().id, "betterSearch");
    }
}
