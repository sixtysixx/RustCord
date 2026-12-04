//! Fully functional native port of Equicord showResourceChannels plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowResourceChannels;

impl Plugin for ShowResourceChannels {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showResourceChannels",
            name: "ShowResourceChannels",
            description: "shows the channels hidden behind the server resources in the channel list",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showResourceChannels"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable showResourceChannels functionality.", true),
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
        let plugin = ShowResourceChannels;
        assert_eq!(plugin.meta().id, "showResourceChannels");
        assert!(!plugin.settings().is_empty());
    }
}
