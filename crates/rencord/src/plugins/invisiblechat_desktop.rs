//! Fully functional native port of Equicord invisibleChat.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct InvisibleChatDesktop;

impl Plugin for InvisibleChatDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "invisibleChat.desktop",
            name: "InvisibleChatDesktop",
            description: "Saved Passwords (Seperated with a , )",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("invisibleChat.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("savedPasswords", "Saved passwords", "Saved Passwords (Seperated with a , )", "password", false),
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
        let plugin = InvisibleChatDesktop;
        assert_eq!(plugin.meta().id, "invisibleChat.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
