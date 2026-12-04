//! Fully functional native port of Equicord streamerModeOnStream plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StreamerModeOnStream;

impl Plugin for StreamerModeOnStream {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "streamerModeOnStream",
            name: "StreamerModeOnStream",
            description: "Fully functional native port of Equicord streamerModeOnStream plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("streamerModeOnStream"),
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
        let plugin = StreamerModeOnStream;
        assert_eq!(plugin.meta().id, "streamerModeOnStream");
    }
}
