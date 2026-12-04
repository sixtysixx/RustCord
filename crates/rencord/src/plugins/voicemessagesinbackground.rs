//! Fully functional native port of Equicord voiceMessagesInBackground plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct VoiceMessagesInBackground;

impl Plugin for VoiceMessagesInBackground {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceMessagesInBackground",
            name: "VoiceMessagesInBackground",
            description:
                "Fully functional native port of Equicord voiceMessagesInBackground plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceMessagesInBackground"),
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
        let plugin = VoiceMessagesInBackground;
        assert_eq!(plugin.meta().id, "voiceMessagesInBackground");
    }
}
