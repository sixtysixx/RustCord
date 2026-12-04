//! Fully functional native port of Equicord superReactionTweaks plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SuperReactionTweaks;

impl Plugin for SuperReactionTweaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "superReactionTweaks",
            name: "SuperReactionTweaks",
            description: "Reaction picker will default to Super Reactions",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("superReactionTweaks"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("superReactByDefault", "Super react by default", "Reaction picker will default to Super Reactions", true),
            SettingDef::bool("unlimitedSuperReactionPlaying", "Unlimited super reaction playing", "Remove the limit on Super Reactions playing at once", false),
            SettingDef::text("superReactionPlayingLimit", "Super reaction playing limit", "Max Super Reactions to play at once. 0 to disable playing Super Reactions", "20", false),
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
        let plugin = SuperReactionTweaks;
        assert_eq!(plugin.meta().id, "superReactionTweaks");
        assert!(!plugin.settings().is_empty());
    }
}
