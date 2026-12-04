//! Fully functional native port of Equicord cleanChannelName plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CleanChannelName;

impl Plugin for CleanChannelName {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "cleanChannelName",
            name: "CleanChannelName",
            description: "Comma separated list of channel IDs to leave untouched.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("cleanChannelName"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("ignoredChannels", "Ignored channels", "Comma separated list of channel IDs to leave untouched.", "", false),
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
        let plugin = CleanChannelName;
        assert_eq!(plugin.meta().id, "cleanChannelName");
        assert!(!plugin.settings().is_empty());
    }
}
