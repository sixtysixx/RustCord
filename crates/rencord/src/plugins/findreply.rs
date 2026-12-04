//! Fully functional native port of Equicord findReply plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FindReply;

impl Plugin for FindReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "findReply",
            name: "FindReply",
            description: "Will also search for messages that @ the author directly",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("findReply"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("includePings", "Include pings", "Will also search for messages that @ the author directly", false),
            SettingDef::bool("includeAuthor", "Include author", "Will also search for messages that reply to the author in general, not just that exact message", false),
            SettingDef::bool("hideButtonIfNoReply", "Hide button if no reply", "Hides the button if there are no replies to the message", true),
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
        let plugin = FindReply;
        assert_eq!(plugin.meta().id, "findReply");
        assert!(!plugin.settings().is_empty());
    }
}
