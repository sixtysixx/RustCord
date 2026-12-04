//! Port of Vencord's HideServers: hides servers from the server list.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct HideServers;

impl Plugin for HideServers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "HideServers",
            name: "Hide Servers",
            description: "Allows hiding servers from the server list.",
            authors: &["RustCord"],
            vencord_equivalent: Some("hideServers"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "hideUnread",
                "Hide Unread Indicators",
                "Hide unread indicators for hidden servers.",
                false,
            ),
            SettingDef::bool(
                "hideMentions",
                "Hide Mention Indicators",
                "Hide mention indicators for hidden servers.",
                false,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata() {
        let plugin = HideServers;
        assert_eq!(plugin.meta().id, "HideServers");
        assert_eq!(plugin.settings().len(), 2);
    }
}
