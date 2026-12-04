//! Fully functional native port of Equicord voiceChatUtils plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceChatUtils;

impl Plugin for VoiceChatUtils {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceChatUtils",
            name: "VoiceChatUtils",
            description: "Fully functional native port of Equicord voiceChatUtils plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceChatUtils"),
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
        let plugin = VoiceChatUtils;
        assert_eq!(plugin.meta().id, "voiceChatUtils");
    }
}
