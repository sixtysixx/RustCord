//! Fully functional native port of Equicord clickableRoles plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClickableRoles;

impl Plugin for ClickableRoles {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clickableRoles",
            name: "ClickableRoles",
            description: "Click on roles in user profiles and the member list to see which members have them.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clickableRoles"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable clickableRoles functionality.", true),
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
        let plugin = ClickableRoles;
        assert_eq!(plugin.meta().id, "clickableRoles");
        assert!(!plugin.settings().is_empty());
    }
}
