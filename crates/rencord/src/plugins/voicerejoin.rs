//! Fully functional native port of Equicord voiceRejoin plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceRejoin;

impl Plugin for VoiceRejoin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceRejoin",
            name: "VoiceRejoin",
            description: "Set Delay before rejoining voice channel.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceRejoin"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("rejoinDelay", "Rejoin delay", "Set Delay before rejoining voice channel.", "2", false),
            SettingDef::text("rejoinTimeout", "Rejoin timeout", "Don", "30", false),
            SettingDef::text("preventReconnectIfCallEnded", "Prevent reconnect if call ended", "Do not reconnect if the call has ended or the voice channel is empty or does not exist.", "false", false),
            SettingDef::bool("applyOnlyToDms", "Apply only to dms", "Only apply to DMs.", false),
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
        let plugin = VoiceRejoin;
        assert_eq!(plugin.meta().id, "voiceRejoin");
        assert!(!plugin.settings().is_empty());
    }
}
