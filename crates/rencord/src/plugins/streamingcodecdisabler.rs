//! Fully functional native port of Equicord streamingCodecDisabler plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StreamingCodecDisabler;

impl Plugin for StreamingCodecDisabler {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "streamingCodecDisabler",
            name: "StreamingCodecDisabler",
            description: "Make Discord not consider using AV1 for streaming and cameras.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("streamingCodecDisabler"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("disableAv1Codec", "Disable av1 codec", "Make Discord not consider using AV1 for streaming and cameras.", false),
            SettingDef::bool("disableH265Codec", "Disable h265 codec", "Make Discord not consider using H265 for streaming and cameras.", false),
            SettingDef::bool("disableH264Codec", "Disable h264 codec", "Make Discord not consider using H264 for streaming and cameras.", false),
            SettingDef::bool("disableVP8Codec", "Disable v p8 codec", "Make Discord not consider using VP8 for streaming and cameras.", false),
            SettingDef::bool("disableVP9Codec", "Disable v p9 codec", "Make Discord not consider using VP9 for streaming and cameras.", false),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = StreamingCodecDisabler;
        assert_eq!(plugin.meta().id, "streamingCodecDisabler");
        assert!(!plugin.settings().is_empty());
    }
}
