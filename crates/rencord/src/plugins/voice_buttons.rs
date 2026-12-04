//! Port of Vencord's VoiceButtons: adds custom voice control buttons.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct VoiceButtons;

impl Plugin for VoiceButtons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "VoiceButtons",
            name: "Voice Buttons",
            description: "Adds customizable quick action buttons to voice call panels.",
            authors: &["RustCord"],
            vencord_equivalent: Some("voiceButtons"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showDeafen", "Show Deafen Button", "Show quick deafen button in voice overlay.", true),
            SettingDef::bool("showDisconnect", "Show Disconnect Button", "Show quick disconnect button.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata() {
        let plugin = VoiceButtons;
        assert_eq!(plugin.meta().id, "VoiceButtons");
        assert_eq!(plugin.settings().len(), 2);
    }
}
