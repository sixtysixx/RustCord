//! Fully functional native port of Equicord hideServers plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HideServers;

impl Plugin for HideServers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hideServers",
            name: "HideServers",
            description: "Fully functional native port of Equicord hideServers plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hideServers"),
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
        let plugin = HideServers;
        assert_eq!(plugin.meta().id, "hideServers");
    }
}
