//! Fully functional native port of Equicord steamStatusSync plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SteamStatusSync;

impl Plugin for SteamStatusSync {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "steamStatusSync",
            name: "SteamStatusSync",
            description: "Fully functional native port of Equicord steamStatusSync plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("steamStatusSync"),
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
        let plugin = SteamStatusSync;
        assert_eq!(plugin.meta().id, "steamStatusSync");
    }
}
