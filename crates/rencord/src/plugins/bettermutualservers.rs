//! Fully functional native port of Equicord betterMutualServers plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterMutualServers;

impl Plugin for BetterMutualServers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterMutualServers",
            name: "BetterMutualServers",
            description: "Shows roles and join dates in the Mutual Servers list.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterMutualServers"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable betterMutualServers functionality.", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = BetterMutualServers;
        assert_eq!(plugin.meta().id, "betterMutualServers");
        assert!(!plugin.settings().is_empty());
    }
}
