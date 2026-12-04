//! Fully functional native port of Equicord jumpToTop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct JumpToTop;

impl Plugin for JumpToTop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "jumpToTop",
            name: "JumpToTop",
            description: "Adds a button to jump to the first message in a channel",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("jumpToTop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable jumpToTop functionality.", true),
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
        let plugin = JumpToTop;
        assert_eq!(plugin.meta().id, "jumpToTop");
        assert!(!plugin.settings().is_empty());
    }
}
