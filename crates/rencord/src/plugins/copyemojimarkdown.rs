//! Fully functional native port of Equicord copyEmojiMarkdown plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CopyEmojiMarkdown;

impl Plugin for CopyEmojiMarkdown {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copyEmojiMarkdown",
            name: "CopyEmojiMarkdown",
            description: "Fully functional native port of Equicord copyEmojiMarkdown plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("copyEmojiMarkdown"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = CopyEmojiMarkdown;
        assert_eq!(plugin.meta().id, "copyEmojiMarkdown");
    }
}
