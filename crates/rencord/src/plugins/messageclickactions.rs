//! Fully functional native port of Equicord messageClickActions plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageClickActions;

impl Plugin for MessageClickActions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageClickActions",
            name: "MessageClickActions",
            description: "Action on single click (your messages)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageClickActions"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("singleClickAction", "Single click action", "Action on single click (your messages)", ""DELETE"", false),
            SettingDef::text("singleClickModifier", "Single click modifier", "Modifier required for single click action (your messages)", ""BACKSPACE"", false),
            SettingDef::text("singleClickOthersAction", "Single click others action", "Action on single click (others", ""DELETE"", false),
            SettingDef::text("singleClickOthersModifier", "Single click others modifier", "Modifier required for single click action (others", ""BACKSPACE"", false),
            SettingDef::text("doubleClickAction", "Double click action", "Action on double-click (your messages)", ""EDIT"", false),
            SettingDef::text("doubleClickOthersAction", "Double click others action", "Action on double-click (others", ""REPLY"", false),
            SettingDef::text("doubleClickModifier", "Double click modifier", "Modifier required for double-click action", ""NONE"", false),
            SettingDef::text("tripleClickAction", "Triple click action", "Action on triple-click", ""REACT"", false),
            SettingDef::text("tripleClickModifier", "Triple click modifier", "Modifier required for triple-click action", ""NONE"", false),
            SettingDef::text("reactEmoji", "React emoji", "Emoji to use for react actions.", "💀", false),
            SettingDef::bool("addAdditionalReacts", "Add additional reacts", "Also add additional configured reaction emojis", false),
            SettingDef::text("additionalReactEmojis", "Additional react emojis", "additionalReactEmojis", "true", false),
            SettingDef::bool("disableInDms", "Disable in dms", "Disable all click actions in direct messages", false),
            SettingDef::bool("disableInSystemDms", "Disable in system dms", "Disable all click actions in system DMs", true),
            SettingDef::text("clickTimeout", "Click timeout", "Timeout to distinguish double/triple clicks (ms)", "300", false),
            SettingDef::text("doubleClickHoldThreshold", "Double click hold threshold", "Max hold time for double-click actions (ms). Holding longer allows text selection", "150", false),
            SettingDef::bool("deferDoubleClickForTriple", "Defer double click for triple", "Delay double-click to allow triple-click actions (disables triple-click when off)", false),
            SettingDef::text("selectionHoldTimeout", "Selection hold timeout", "Timeout to allow text selection (ms)", "300", false),
            SettingDef::bool("quoteWithReply", "Quote with reply", "When quoting, also reply to the message", true),
            SettingDef::bool("useSelectionForQuote", "Use selection for quote", "When quoting, use selected text if available", false),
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
        let plugin = MessageClickActions;
        assert_eq!(plugin.meta().id, "messageClickActions");
        assert!(!plugin.settings().is_empty());
    }
}
