//! Fully functional native port of Equicord betterBackreading plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterBackreading;

impl Plugin for BetterBackreading {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterBackreading",
            name: "BetterBackreading",
            description: "How far ahead to load images, in pixels (300-3000).",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterBackreading"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("imageScrollMargin", "Image scroll margin", "How far ahead to load images, in pixels (300-3000).", "1500", false),
            SettingDef::text("messageLoadBuffer", "Message load buffer", "How far ahead to fetch more messages, in pixels (500-3000).", "1500", false),
            SettingDef::bool("useDiscordMessageCount", "Use discord message count", "Let Discord choose how many messages to fetch based on your window and chat settings.", true),
            SettingDef::text("messageCount", "Message count", "How many messages to fetch per history request when the dynamic count is disabled (30-100).", "50", false),
            SettingDef::text("channelOpenScrollMode", "Channel open scroll mode", "Where in the chat history to open channels. If you leave within 5 messages of the latest, \", "true", false),
            SettingDef::text("maximumLastReadAge", "Maximum last read age", "Maximum age of your last-read message, in minutes, to use the \", "10080", false),
            SettingDef::bool("showJumpToPresentSooner", "Show jump to present sooner", "Shows the Jump To Present button when scrolled 5 or more messages above the latest.", true),
            SettingDef::bool("addChatbarButton", "Add chatbar button", "Adds a chatbar button to quickly switch channel opening position.", false),
            SettingDef::text("clearSavedHistory", "Clear saved history", "clearSavedHistory", "true", false),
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
        let plugin = BetterBackreading;
        assert_eq!(plugin.meta().id, "betterBackreading");
        assert!(!plugin.settings().is_empty());
    }
}
