//! Port of Vencord's ServerInfo: shows server details and member statistics.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct ServerInfo;

impl Plugin for ServerInfo {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ServerInfo",
            name: "Server Info",
            description: "Displays detailed server information and member stats in headers.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ServerInfo"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "showCreatedDate",
                "Show Created Date",
                "Show server creation date in header.",
                true,
            ),
            SettingDef::bool(
                "showBoostCount",
                "Show Boost Count",
                "Show nitro boost count.",
                true,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_and_settings() {
        let plugin = ServerInfo;
        let meta = plugin.meta();
        assert_eq!(meta.id, "ServerInfo");
        assert!(meta.default_enabled);
        assert_eq!(plugin.settings().len(), 2);
    }
}
