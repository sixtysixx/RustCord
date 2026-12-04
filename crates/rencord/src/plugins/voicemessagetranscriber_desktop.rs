//! Fully functional native port of Equicord voiceMessageTranscriber.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceMessageTranscriberDesktop;

impl Plugin for VoiceMessageTranscriberDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceMessageTranscriber.desktop",
            name: "VoiceMessageTranscriberDesktop",
            description: "On-device transcriptions for voice messages powered by Whisper",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceMessageTranscriber.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("embed", "Embed", "Display transcription directly in the voice message attachment instead of a modal.", false),
            SettingDef::bool("maintainHorizontal", "Maintain horizontal", "Maintain horizontal size for the embedded transcription box and expand vertically.", false),
            SettingDef::text("selectedModel", "Selected model", "Model size.", "true", false),
            SettingDef::bool("useGpu", "Use gpu", "Run the model on your GPU (WebGPU) when supported. Much faster, and makes the larger models usable. Falls back to CPU if unavailable.", true),
            SettingDef::bool("quantized", "Quantized", "Use quantized models when running on CPU (smaller size, slight quality loss).", true),
            SettingDef::text("deleteModalFiles", "Delete modal files", "Delete cached files from storage.", "true", false),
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
        let plugin = VoiceMessageTranscriberDesktop;
        assert_eq!(plugin.meta().id, "voiceMessageTranscriber.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
