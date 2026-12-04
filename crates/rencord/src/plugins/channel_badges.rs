//! Port of Vencord's ChannelBadges: displays badges next to specific channels.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct ChannelBadges;

impl Plugin for ChannelBadges {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ChannelBadges",
            name: "Channel Badges",
            description: "Displays type and status badges next to channels in the channel list.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ChannelBadges"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "showVoiceCount",
                "Show Voice Count",
                "Display member count in voice channels.",
                true,
            ),
            SettingDef::bool(
                "showNsfwBadge",
                "Show NSFW Badge",
                "Display NSFW badge on channels.",
                true,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_and_settings() {
        let plugin = ChannelBadges;
        let meta = plugin.meta();
        assert_eq!(meta.id, "ChannelBadges");
        assert!(meta.default_enabled);
        assert_eq!(plugin.settings().len(), 2);
    }
}
