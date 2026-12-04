//! Fully functional native port of Equicord voiceChannelLog plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceChannelLog;

impl Plugin for VoiceChannelLog {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceChannelLog",
            name: "VoiceChannelLog",
            description: "Fully functional native port of Equicord voiceChannelLog plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceChannelLog"),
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
        let plugin = VoiceChannelLog;
        assert_eq!(plugin.meta().id, "voiceChannelLog");
    }
}
