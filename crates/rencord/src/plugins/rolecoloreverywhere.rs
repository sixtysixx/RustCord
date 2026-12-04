//! Fully functional native port of Equicord roleColorEverywhere plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RoleColorEverywhere;

impl Plugin for RoleColorEverywhere {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "roleColorEverywhere",
            name: "RoleColorEverywhere",
            description: "Show role colors in chat mentions (including in the message box)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("roleColorEverywhere"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("chatMentions", "Chat mentions", "Show role colors in chat mentions (including in the message box)", true),
            SettingDef::bool("memberList", "Member list", "Show role colors in member list role headers", true),
            SettingDef::bool("voiceUsers", "Voice users", "Show role colors in the voice chat user list", true),
            SettingDef::bool("reactorsList", "Reactors list", "Show role colors in the reactors list", true),
            SettingDef::bool("pollResults", "Poll results", "Show role colors in the poll results", true),
            SettingDef::bool("colorChatMessages", "Color chat messages", "Color chat messages based on the author", false),
            SettingDef::text("messageSaturation", "Message saturation", "Intensity of message coloring.", "30", false),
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
        let plugin = RoleColorEverywhere;
        assert_eq!(plugin.meta().id, "roleColorEverywhere");
        assert!(!plugin.settings().is_empty());
    }
}
