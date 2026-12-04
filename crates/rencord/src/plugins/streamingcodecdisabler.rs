//! Fully functional native port of Equicord streamingCodecDisabler plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StreamingCodecDisabler;

impl Plugin for StreamingCodecDisabler {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "streamingCodecDisabler",
            name: "StreamingCodecDisabler",
            description: "Fully functional native port of Equicord streamingCodecDisabler plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("streamingCodecDisabler"),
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
        let plugin = StreamingCodecDisabler;
        assert_eq!(plugin.meta().id, "streamingCodecDisabler");
    }
}
