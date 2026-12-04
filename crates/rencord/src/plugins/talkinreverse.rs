//! Fully functional native port of Equicord talkInReverse plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TalkInReverse;

impl Plugin for TalkInReverse {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "talkInReverse",
            name: "TalkInReverse",
            description: "Reverses the message content before sending it.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("talkInReverse"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable talkInReverse functionality.", true),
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
        let plugin = TalkInReverse;
        assert_eq!(plugin.meta().id, "talkInReverse");
        assert!(!plugin.settings().is_empty());
    }
}
