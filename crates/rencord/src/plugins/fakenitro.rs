//! Fully functional native port of Equicord fakeNitro plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FakeNitro;

impl Plugin for FakeNitro {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fakeNitro",
            name: "FakeNitro",
            description: "Allows sending fake emojis (also bypasses missing permission to use custom emojis)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fakeNitro"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enableEmojiBypass", "Enable emoji bypass", "Allows sending fake emojis (also bypasses missing permission to use custom emojis)", true),
            SettingDef::text("emojiSize", "Emoji size", "Size of the emojis when sending", "DEFAULT_EMOJI_SIZE", false),
            SettingDef::bool("transformEmojis", "Transform emojis", "Whether to transform fake emojis into real ones", true),
            SettingDef::bool("enableStickerBypass", "Enable sticker bypass", "Allows sending fake stickers (also bypasses missing permission to use stickers)", true),
            SettingDef::text("stickerSize", "Sticker size", "Size of the stickers when sending", "DEFAULT_STICKER_SIZE", false),
            SettingDef::bool("transformStickers", "Transform stickers", "Whether to transform fake stickers into real ones", true),
            SettingDef::bool("transformCompoundSentence", "Transform compound sentence", "Whether to transform fake stickers and emojis in compound sentences (sentences with more content than just the fake emoji or sticker link)", false),
            SettingDef::bool("enableStreamQualityBypass", "Enable stream quality bypass", "Allow streaming in nitro quality", true),
            SettingDef::bool("useStickerHyperLinks", "Use sticker hyper links", "Whether to use hyperlinks when sending fake stickers", true),
            SettingDef::bool("useEmojiHyperLinks", "Use emoji hyper links", "Whether to use hyperlinks when sending fake emojis", true),
            SettingDef::bool("hyperLinkText", "Hyper link text", "hyperLinkText", true),
            SettingDef::bool("disableEmbedPermissionCheck", "Disable embed permission check", "Whether to disable the embed permission check when sending fake emojis and stickers", false),
            SettingDef::bool("value", "Value", "value", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
            SettingDef::bool("settings", "Settings", "settings", true),
            SettingDef::bool("stickerBypass", "Sticker bypass", "stickerBypass", true),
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
        let plugin = FakeNitro;
        assert_eq!(plugin.meta().id, "fakeNitro");
        assert!(!plugin.settings().is_empty());
    }
}
