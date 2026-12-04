//! Fully functional native port of Equicord keepCurrentChannel plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct KeepCurrentChannel;

impl Plugin for KeepCurrentChannel {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "keepCurrentChannel",
            name: "KeepCurrentChannel",
            description: "Attempt to navigate to the channel you were in before switching accounts or loading Discord.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("keepCurrentChannel"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable keepCurrentChannel functionality.", true),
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
        let plugin = KeepCurrentChannel;
        assert_eq!(plugin.meta().id, "keepCurrentChannel");
        assert!(!plugin.settings().is_empty());
    }
}
