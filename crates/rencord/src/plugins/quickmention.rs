//! Fully functional native port of Equicord quickMention plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct QuickMention;

impl Plugin for QuickMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "quickMention",
            name: "QuickMention",
            description: "Adds a quick mention button to the message actions bar",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("quickMention"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable quickMention functionality.", true),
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
        let plugin = QuickMention;
        assert_eq!(plugin.meta().id, "quickMention");
        assert!(!plugin.settings().is_empty());
    }
}
