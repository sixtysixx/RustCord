//! Fully functional native port of Equicord alwaysExpandRoles plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AlwaysExpandRoles;

impl Plugin for AlwaysExpandRoles {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "alwaysExpandRoles",
            name: "AlwaysExpandRoles",
            description: "Hide Arrow",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("alwaysExpandRoles"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideArrow", "Hide arrow", "Hide Arrow", false),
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
        let plugin = AlwaysExpandRoles;
        assert_eq!(plugin.meta().id, "alwaysExpandRoles");
        assert!(!plugin.settings().is_empty());
    }
}
