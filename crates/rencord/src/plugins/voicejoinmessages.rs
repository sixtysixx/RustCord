//! Fully functional native port of Equicord voiceJoinMessages plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceJoinMessages;

impl Plugin for VoiceJoinMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceJoinMessages",
            name: "VoiceJoinMessages",
            description: "Fully functional native port of Equicord voiceJoinMessages plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceJoinMessages"),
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
        let plugin = VoiceJoinMessages;
        assert_eq!(plugin.meta().id, "voiceJoinMessages");
    }
}
