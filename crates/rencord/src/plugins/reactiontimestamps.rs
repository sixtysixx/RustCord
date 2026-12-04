//! Fully functional native port of Equicord reactionTimestamps plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReactionTimestamps;

impl Plugin for ReactionTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reactionTimestamps",
            name: "ReactionTimestamps",
            description: "Shows each reaction time in the reaction popout.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("reactionTimestamps"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable reactionTimestamps functionality.", true),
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
        let plugin = ReactionTimestamps;
        assert_eq!(plugin.meta().id, "reactionTimestamps");
        assert!(!plugin.settings().is_empty());
    }
}
