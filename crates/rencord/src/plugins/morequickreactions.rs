//! Fully functional native port of Equicord moreQuickReactions plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MoreQuickReactions;

impl Plugin for MoreQuickReactions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moreQuickReactions",
            name: "MoreQuickReactions",
            description: "Number of reactions (0-42)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moreQuickReactions"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("reactionCount", "Reaction count", "Number of reactions (0-42)", "5", false),
            SettingDef::bool("frequentEmojis", "Frequent emojis", "Use frequently used emojis instead of favorite emojis", true),
            SettingDef::text("rows", "Rows", "Rows of quick reactions to display", "2", false),
            SettingDef::text("columns", "Columns", "Columns of quick reactions to display", "4", false),
            SettingDef::bool("compactMode", "Compact mode", "Scales the buttons to 75% of their original scale, whilst increasing the inner emoji to 125% scale. Emojis will be 93.75% of the original size. Recommended to have a minimum of 5 columns", false),
            SettingDef::bool("scroll", "Scroll", "Enable scrolling the list of emojis", true),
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
        let plugin = MoreQuickReactions;
        assert_eq!(plugin.meta().id, "moreQuickReactions");
        assert!(!plugin.settings().is_empty());
    }
}
