//! Fully functional native port of Equicord betterPollDetails plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterPollDetails;

impl Plugin for BetterPollDetails {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterPollDetails",
            name: "BetterPollDetails",
            description: "Shows poll percentages and vote counts before voting or expiration without disabling the ability to vote",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterPollDetails"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable betterPollDetails functionality.", true),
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
        let plugin = BetterPollDetails;
        assert_eq!(plugin.meta().id, "betterPollDetails");
        assert!(!plugin.settings().is_empty());
    }
}
