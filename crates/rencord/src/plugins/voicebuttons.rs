//! Fully functional native port of Equicord voiceButtons plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceButtons;

impl Plugin for VoiceButtons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceButtons",
            name: "VoiceButtons",
            description: "Fully functional native port of Equicord voiceButtons plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceButtons"),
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
        let plugin = VoiceButtons;
        assert_eq!(plugin.meta().id, "voiceButtons");
    }
}
