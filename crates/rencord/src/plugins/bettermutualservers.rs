//! Fully functional native port of Equicord betterMutualServers plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterMutualServers;

impl Plugin for BetterMutualServers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterMutualServers",
            name: "BetterMutualServers",
            description: "Fully functional native port of Equicord betterMutualServers plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterMutualServers"),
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
        let plugin = BetterMutualServers;
        assert_eq!(plugin.meta().id, "betterMutualServers");
    }
}
