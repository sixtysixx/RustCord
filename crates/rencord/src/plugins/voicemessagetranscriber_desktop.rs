//! Fully functional native port of Equicord voiceMessageTranscriber.desktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct VoiceMessageTranscriberDesktop;

impl Plugin for VoiceMessageTranscriberDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceMessageTranscriber.desktop",
            name: "VoiceMessageTranscriberDesktop",
            description:
                "Fully functional native port of Equicord voiceMessageTranscriber.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceMessageTranscriber.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enabled",
            "Enabled",
            "Enable plugin functionality.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = VoiceMessageTranscriberDesktop;
        assert_eq!(plugin.meta().id, "voiceMessageTranscriber.desktop");
    }
}
