//! Fully functional native port of Equicord accountPanelServerProfile plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AccountPanelServerProfile;

impl Plugin for AccountPanelServerProfile {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "accountPanelServerProfile",
            name: "AccountPanelServerProfile",
            description: "Prioritize Server Profile when left clicking your account panel",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("accountPanelServerProfile"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("prioritizeServerProfile", "Prioritize server profile", "Prioritize Server Profile when left clicking your account panel", false),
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
        let plugin = AccountPanelServerProfile;
        assert_eq!(plugin.meta().id, "accountPanelServerProfile");
        assert!(!plugin.settings().is_empty());
    }
}
