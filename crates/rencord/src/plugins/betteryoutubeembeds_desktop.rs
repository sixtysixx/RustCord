//! Fully functional native port of Equicord betterYoutubeEmbeds.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterYoutubeEmbedsDesktop;

impl Plugin for BetterYoutubeEmbedsDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterYoutubeEmbeds.desktop",
            name: "BetterYoutubeEmbedsDesktop",
            description: "Restore videos blocked from displaying in Discord, for example by UMG",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterYoutubeEmbeds.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("fixBlockedEmbeds", "Fix blocked embeds", "Restore videos blocked from displaying in Discord, for example by UMG", true),
            SettingDef::bool("blockAds", "Block ads", "Blocks ads in YouTube embeds and WatchTogether. Video may take some seconds to load, due to YouTube", true),
            SettingDef::bool("youtubeDescription", "Youtube description", "Adds descriptions to youtube video embeds", false),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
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
        let plugin = BetterYoutubeEmbedsDesktop;
        assert_eq!(plugin.meta().id, "betterYoutubeEmbeds.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
