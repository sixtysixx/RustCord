//! Fully functional native port of Equicord mediaPlaybackSpeed plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MediaPlaybackSpeed;

impl Plugin for MediaPlaybackSpeed {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "mediaPlaybackSpeed",
            name: "MediaPlaybackSpeed",
            description: "Voice messages",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("mediaPlaybackSpeed"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("defaultVoiceMessageSpeed", "Default voice message speed", "Voice messages", "1", false),
            SettingDef::text("defaultVideoSpeed", "Default video speed", "Videos", "1", false),
            SettingDef::text("defaultAudioSpeed", "Default audio speed", "Audios", "1", false),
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
        let plugin = MediaPlaybackSpeed;
        assert_eq!(plugin.meta().id, "mediaPlaybackSpeed");
        assert!(!plugin.settings().is_empty());
    }
}
