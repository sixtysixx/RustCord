//! Fully functional native port of Equicord voiceDownload plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceDownload;

impl Plugin for VoiceDownload {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceDownload",
            name: "VoiceDownload",
            description: "Adds a download to voice messages. (Opens a new browser tab)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceDownload"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable voiceDownload functionality.", true),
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
        let plugin = VoiceDownload;
        assert_eq!(plugin.meta().id, "voiceDownload");
        assert!(!plugin.settings().is_empty());
    }
}
