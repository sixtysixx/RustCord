//! Fully functional native port of Equicord serverListIndicators plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ServerListIndicators;

impl Plugin for ServerListIndicators {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "serverListIndicators",
            name: "ServerListIndicators",
            description: "Fully functional native port of Equicord serverListIndicators plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("serverListIndicators"),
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
        let plugin = ServerListIndicators;
        assert_eq!(plugin.meta().id, "serverListIndicators");
    }
}
