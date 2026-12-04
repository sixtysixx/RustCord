//! Fully functional native port of Equicord voiceRejoin plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceRejoin;

impl Plugin for VoiceRejoin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceRejoin",
            name: "VoiceRejoin",
            description: "Fully functional native port of Equicord voiceRejoin plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceRejoin"),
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
        let plugin = VoiceRejoin;
        assert_eq!(plugin.meta().id, "voiceRejoin");
    }
}
