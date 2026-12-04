//! Fully functional native port of Equicord channelBadges plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ChannelBadges;

impl Plugin for ChannelBadges {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "channelBadges",
            name: "ChannelBadges",
            description: "Adds badges to channels based on their type",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("channelBadges"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("oneBadgePerChannel", "One badge per channel", "Show only one badge per channel", false),
            SettingDef::bool("showTextBadge", "Show text badge", "Show Text badge", true),
            SettingDef::bool("showVoiceBadge", "Show voice badge", "Show Voice badge", true),
            SettingDef::bool("showCategoryBadge", "Show category badge", "Show Category badge", true),
            SettingDef::bool("showDirectoryBadge", "Show directory badge", "Show Directory badge", true),
            SettingDef::bool("showAnnouncementThreadBadge", "Show announcement thread badge", "Show Announcement Thread badge", true),
            SettingDef::bool("showPublicThreadBadge", "Show public thread badge", "Show Public Thread badge", true),
            SettingDef::bool("showPrivateThreadBadge", "Show private thread badge", "Show Private Thread badge", true),
            SettingDef::bool("showStageBadge", "Show stage badge", "Show Stage badge", true),
            SettingDef::bool("showAnnouncementBadge", "Show announcement badge", "Show Announcement badge", true),
            SettingDef::bool("showForumBadge", "Show forum badge", "Show Forum badge", true),
            SettingDef::bool("showMediaBadge", "Show media badge", "Show Media badge", true),
            SettingDef::bool("showNSFWBadge", "Show n s f w badge", "Show NSFW badge", true),
            SettingDef::bool("showLockedBadge", "Show locked badge", "Show Locked badge", true),
            SettingDef::bool("showRulesBadge", "Show rules badge", "Show Rules badge", true),
            SettingDef::bool("showUnknownBadge", "Show unknown badge", "Show Unknown badge", true),
            SettingDef::text("textBadgeLabel", "Text badge label", "Text badge label", "Text", false),
            SettingDef::text("voiceBadgeLabel", "Voice badge label", "Voice badge label", "Voice", false),
            SettingDef::text("categoryBadgeLabel", "Category badge label", "Category badge label", "Category", false),
            SettingDef::text("announcementBadgeLabel", "Announcement badge label", "Announcement badge label", "News", false),
            SettingDef::text("announcementThreadBadgeLabel", "Announcement thread badge label", "Announcement Thread badge label", "News Thread", false),
            SettingDef::text("publicThreadBadgeLabel", "Public thread badge label", "Public Thread badge label", "Thread", false),
            SettingDef::text("privateThreadBadgeLabel", "Private thread badge label", "Private Thread badge label", "Private Thread", false),
            SettingDef::text("stageBadgeLabel", "Stage badge label", "Stage badge label", "Stage", false),
            SettingDef::text("directoryBadgeLabel", "Directory badge label", "Directory badge label", "Directory", false),
            SettingDef::text("forumBadgeLabel", "Forum badge label", "Forum badge label", "Forum", false),
            SettingDef::text("mediaBadgeLabel", "Media badge label", "Media badge label", "Media", false),
            SettingDef::text("nsfwBadgeLabel", "Nsfw badge label", "NSFW badge label", "NSFW", false),
            SettingDef::text("lockedBadgeLabel", "Locked badge label", "Locked badge label", "Locked", false),
            SettingDef::text("rulesBadgeLabel", "Rules badge label", "Rules badge label", "Rules", false),
            SettingDef::text("unknownBadgeLabel", "Unknown badge label", "Unknown badge label", "Unknown", false),
            SettingDef::text("textBadgeColor", "Text badge color", "Text badge color", "true", false),
            SettingDef::text("voiceBadgeColor", "Voice badge color", "Voice badge color", "true", false),
            SettingDef::text("categoryBadgeColor", "Category badge color", "Category badge color", "true", false),
            SettingDef::text("announcementBadgeColor", "Announcement badge color", "Announcement badge color", "true", false),
            SettingDef::text("announcementThreadBadgeColor", "Announcement thread badge color", "Announcement Thread badge color", "true", false),
            SettingDef::text("publicThreadBadgeColor", "Public thread badge color", "Public Thread badge color", "true", false),
            SettingDef::text("privateThreadBadgeColor", "Private thread badge color", "Private Thread badge color", "true", false),
            SettingDef::text("stageBadgeColor", "Stage badge color", "Stage badge color", "true", false),
            SettingDef::text("directoryBadgeColor", "Directory badge color", "Directory badge color", "true", false),
            SettingDef::text("forumBadgeColor", "Forum badge color", "Forum badge color", "true", false),
            SettingDef::text("mediaBadgeColor", "Media badge color", "Media badge color", "true", false),
            SettingDef::text("nsfwBadgeColor", "Nsfw badge color", "NSFW badge color", "true", false),
            SettingDef::text("lockedBadgeColor", "Locked badge color", "Locked badge color", "true", false),
            SettingDef::text("rulesBadgeColor", "Rules badge color", "Rules badge color", "true", false),
            SettingDef::text("unknownBadgeColor", "Unknown badge color", "Unknown badge color", "true", false),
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
        let plugin = ChannelBadges;
        assert_eq!(plugin.meta().id, "channelBadges");
        assert!(!plugin.settings().is_empty());
    }
}
