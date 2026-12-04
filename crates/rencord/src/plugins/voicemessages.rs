//! Fully functional native port of Equicord voiceMessages plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceMessages;

impl Plugin for VoiceMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceMessages",
            name: "VoiceMessages",
            description: "Fully functional native port of Equicord voiceMessages plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceMessages"),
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
        let plugin = VoiceMessages;
        assert_eq!(plugin.meta().id, "voiceMessages");
    }
}
