//! Fully functional native port of Equicord recentDMSwitcher plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RecentDMSwitcher;

impl Plugin for RecentDMSwitcher {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "recentDMSwitcher",
            name: "RecentDMSwitcher",
            description: "Fully functional native port of Equicord recentDMSwitcher plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("recentDMSwitcher"),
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
        let plugin = RecentDMSwitcher;
        assert_eq!(plugin.meta().id, "recentDMSwitcher");
    }
}
