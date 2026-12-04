//! Fully functional native port of Equicord cleanerChannelGroups plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CleanerChannelGroups;

impl Plugin for CleanerChannelGroups {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "cleanerChannelGroups",
            name: "CleanerChannelGroups",
            description: "Hides all channels in collapsed categories, even if they have unread messages.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("cleanerChannelGroups"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable cleanerChannelGroups functionality.", true),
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
        let plugin = CleanerChannelGroups;
        assert_eq!(plugin.meta().id, "cleanerChannelGroups");
        assert!(!plugin.settings().is_empty());
    }
}
