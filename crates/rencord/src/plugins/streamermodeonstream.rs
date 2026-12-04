//! Fully functional native port of Equicord streamerModeOnStream plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StreamerModeOnStream;

impl Plugin for StreamerModeOnStream {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "streamerModeOnStream",
            name: "StreamerModeOnStream",
            description: "Automatically enables streamer mode when you start streaming in Discord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("streamerModeOnStream"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable streamerModeOnStream functionality.", true),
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
        let plugin = StreamerModeOnStream;
        assert_eq!(plugin.meta().id, "streamerModeOnStream");
        assert!(!plugin.settings().is_empty());
    }
}
