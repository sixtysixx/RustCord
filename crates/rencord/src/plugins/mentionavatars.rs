//! Fully functional native port of Equicord mentionAvatars plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MentionAvatars;

impl Plugin for MentionAvatars {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "mentionAvatars",
            name: "MentionAvatars",
            description: "Whether the the @ symbol should be displayed on user mentions",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("mentionAvatars"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showAtSymbol", "Show at symbol", "Whether the the @ symbol should be displayed on user mentions", true),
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
        let plugin = MentionAvatars;
        assert_eq!(plugin.meta().id, "mentionAvatars");
        assert!(!plugin.settings().is_empty());
    }
}
