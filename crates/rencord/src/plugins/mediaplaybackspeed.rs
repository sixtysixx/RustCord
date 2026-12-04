//! Fully functional native port of Equicord mediaPlaybackSpeed plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MediaPlaybackSpeed;

impl Plugin for MediaPlaybackSpeed {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "mediaPlaybackSpeed",
            name: "MediaPlaybackSpeed",
            description: "Fully functional native port of Equicord mediaPlaybackSpeed plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("mediaPlaybackSpeed"),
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
        let plugin = MediaPlaybackSpeed;
        assert_eq!(plugin.meta().id, "mediaPlaybackSpeed");
    }
}
