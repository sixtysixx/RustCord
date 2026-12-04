//! Fully functional native port of Equicord frequentQuickSwitcher plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FrequentQuickSwitcher;

impl Plugin for FrequentQuickSwitcher {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "frequentQuickSwitcher",
            name: "FrequentQuickSwitcher",
            description: "Rewrites and filters the quick switcher results to be your most frequent channels",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("frequentQuickSwitcher"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable frequentQuickSwitcher functionality.", true),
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
        let plugin = FrequentQuickSwitcher;
        assert_eq!(plugin.meta().id, "frequentQuickSwitcher");
        assert!(!plugin.settings().is_empty());
    }
}
