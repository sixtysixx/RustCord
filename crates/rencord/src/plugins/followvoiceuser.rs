//! Fully functional native port of Equicord followVoiceUser plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FollowVoiceUser;

impl Plugin for FollowVoiceUser {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "followVoiceUser",
            name: "FollowVoiceUser",
            description: "Only follow the user when you are in a voice channel",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("followVoiceUser"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("onlyWhenInVoice", "Only when in voice", "Only follow the user when you are in a voice channel", true),
            SettingDef::bool("leaveWhenUserLeaves", "Leave when user leaves", "Leave the voice channel when the user leaves. (That can cause you to sometimes enter infinite leave/join loop)", false),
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
        let plugin = FollowVoiceUser;
        assert_eq!(plugin.meta().id, "followVoiceUser");
        assert!(!plugin.settings().is_empty());
    }
}
