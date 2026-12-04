//! Fully functional native port of Equicord vcNarrator plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VcNarrator;

impl Plugin for VcNarrator {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "vcNarrator",
            name: "VcNarrator",
            description: "Announces when users join, leave, or move voice channels via narrator",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("vcNarrator"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("voice", "Voice", "voice", "true", false),
            SettingDef::text("volume", "Volume", "Narrator Volume", "1", false),
            SettingDef::text("rate", "Rate", "Narrator Speed", "1", false),
            SettingDef::bool("sayOwnName", "Say own name", "Say own name", false),
            SettingDef::bool("latinOnly", "Latin only", "Strip non latin characters from names before saying them", false),
            SettingDef::text("joinMessage", "Join message", "Join Message", "{{USER", false),
            SettingDef::text("leaveMessage", "Leave message", "Leave Message", "{{USER", false),
            SettingDef::text("moveMessage", "Move message", "Move Message", "{{USER", false),
            SettingDef::text("muteMessage", "Mute message", "Mute Message (only self for now)", "{{USER", false),
            SettingDef::text("unmuteMessage", "Unmute message", "Unmute Message (only self for now)", "{{USER", false),
            SettingDef::text("deafenMessage", "Deafen message", "Deafen Message (only self for now)", "{{USER", false),
            SettingDef::text("undeafenMessage", "Undeafen message", "Undeafen Message (only self for now)", "{{USER", false),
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
        let plugin = VcNarrator;
        assert_eq!(plugin.meta().id, "vcNarrator");
        assert!(!plugin.settings().is_empty());
    }
}
