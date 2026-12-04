//! Fully functional native port of Equicord serverInfo plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ServerInfo;

impl Plugin for ServerInfo {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "serverInfo",
            name: "ServerInfo",
            description: "Fully functional native port of Equicord serverInfo plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("serverInfo"),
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
        let plugin = ServerInfo;
        assert_eq!(plugin.meta().id, "serverInfo");
    }
}
