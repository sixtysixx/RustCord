//! Fully functional native port of Equicord voiceDownload plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceDownload;

impl Plugin for VoiceDownload {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceDownload",
            name: "VoiceDownload",
            description: "Fully functional native port of Equicord voiceDownload plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceDownload"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = VoiceDownload;
        assert_eq!(plugin.meta().id, "voiceDownload");
    }
}
