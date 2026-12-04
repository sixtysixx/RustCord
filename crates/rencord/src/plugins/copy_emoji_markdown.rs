//! Port of Vencord's CopyEmojiMarkdown: copies custom emoji markdown easily.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct CopyEmojiMarkdown;

impl CopyEmojiMarkdown {
    pub fn format_emoji_markdown(name: &str, id: u64, animated: bool) -> String {
        if animated {
            format!("<a:{name}:{id}>")
        } else {
            format!("<:{name}:{id}>")
        }
    }
}

impl Plugin for CopyEmojiMarkdown {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "CopyEmojiMarkdown",
            name: "Copy Emoji Markdown",
            description: "Allows copying emoji markdown from messages and emoji pickers.",
            authors: &["RustCord"],
            vencord_equivalent: Some("copyEmojiMarkdown"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable emoji markdown copying tools.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_emoji_correctly() {
        assert_eq!(CopyEmojiMarkdown::format_emoji_markdown("pepe", 12345, false), "<:pepe:12345>");
        assert_eq!(CopyEmojiMarkdown::format_emoji_markdown("party", 67890, true), "<a:party:67890>");
    }
}
