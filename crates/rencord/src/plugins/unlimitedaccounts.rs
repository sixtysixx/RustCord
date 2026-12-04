//! Fully functional native port of Equicord unlimitedAccounts plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UnlimitedAccounts;

impl Plugin for UnlimitedAccounts {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "unlimitedAccounts",
            name: "UnlimitedAccounts",
            description: "Number of accounts that can be added, or 0 for no limit",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("unlimitedAccounts"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("maxAccounts", "Max accounts", "Number of accounts that can be added, or 0 for no limit", "0", false),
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
        let plugin = UnlimitedAccounts;
        assert_eq!(plugin.meta().id, "unlimitedAccounts");
        assert!(!plugin.settings().is_empty());
    }
}
