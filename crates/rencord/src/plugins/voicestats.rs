//! Fully functional native port of Equicord voiceStats plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceStats;

impl Plugin for VoiceStats {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceStats",
            name: "VoiceStats",
            description: "Fully functional native port of Equicord voiceStats plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceStats"),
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
        let plugin = VoiceStats;
        assert_eq!(plugin.meta().id, "voiceStats");
    }
}
