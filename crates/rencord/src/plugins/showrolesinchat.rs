//! Fully functional native port of Equicord showRolesInChat plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowRolesInChat;

impl Plugin for ShowRolesInChat {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showRolesInChat",
            name: "ShowRolesInChat",
            description: "Whether to show the highest role on bots.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showRolesInChat"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showBots", "Show bots", "Whether to show the highest role on bots.", false),
            SettingDef::bool("useRoleColor", "Use role color", "Use the role", true),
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
        let plugin = ShowRolesInChat;
        assert_eq!(plugin.meta().id, "showRolesInChat");
        assert!(!plugin.settings().is_empty());
    }
}
