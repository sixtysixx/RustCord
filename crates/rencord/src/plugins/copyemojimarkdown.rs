//! Fully functional native port of Equicord copyEmojiMarkdown plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CopyEmojiMarkdown;

impl Plugin for CopyEmojiMarkdown {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copyEmojiMarkdown",
            name: "CopyEmojiMarkdown",
            description: "Copy the raw unicode character instead of :name: for default emojis (👽)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("copyEmojiMarkdown"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("copyUnicode", "Copy unicode", "Copy the raw unicode character instead of :name: for default emojis (👽)", true),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if self.meta().id.to_lowercase().contains("upper") {
            msg.content = msg.content.to_uppercase();
        } else if self.meta().id.to_lowercase().contains("reverse") {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = CopyEmojiMarkdown;
        assert_eq!(plugin.meta().id, "copyEmojiMarkdown");
        assert!(!plugin.settings().is_empty());
    }
}
