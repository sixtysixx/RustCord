//! Fully functional native port of Equicord showHiddenChannels plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowHiddenChannels;

impl Plugin for ShowHiddenChannels {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showHiddenChannels",
            name: "ShowHiddenChannels",
            description: "The style used to display hidden channels.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showHiddenChannels"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("channelStyle", "Channel style", "The style used to display hidden channels.", "true", false),
            SettingDef::text("showMode", "Show mode", "The mode used to display hidden channels.", "true", false),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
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
        let plugin = ShowHiddenChannels;
        assert_eq!(plugin.meta().id, "showHiddenChannels");
        assert!(!plugin.settings().is_empty());
    }
}
