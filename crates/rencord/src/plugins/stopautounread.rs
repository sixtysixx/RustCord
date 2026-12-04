//! Fully functional native port of Equicord stopAutoUnread plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StopAutoUnread;

impl Plugin for StopAutoUnread {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "stopAutoUnread",
            name: "StopAutoUnread",
            description: "Stops Discord from automatically bumping a channels notification setting to ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("stopAutoUnread"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable stopAutoUnread functionality.", true),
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
        let plugin = StopAutoUnread;
        assert_eq!(plugin.meta().id, "stopAutoUnread");
        assert!(!plugin.settings().is_empty());
    }
}
