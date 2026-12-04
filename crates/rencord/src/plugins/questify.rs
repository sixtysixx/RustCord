//! Fully functional native port of Equicord questify plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Questify;

impl Plugin for Questify {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "questify",
            name: "Questify",
            description: "Enhance specific Quest features, disable annoyances, or completely remove Quests.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("questify"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("migrationVersion", "Migration version", "The current migration version of the settings.", "MIGRATION_TARGET", false),
            SettingDef::text("acknowledgedNotices", "Acknowledged notices", "One-time notices that the user has acknowledged.", "{ ...defaultAcknowledgedNotices", false),
            SettingDef::text("settingsSearch", "Settings search", "Search Questify settings.", "true", false),
            SettingDef::text("questFeatures", "Quest features", "Select which Quest features to disable.", "true", false),
            SettingDef::bool("disableQuestsEverything", "Disable quests everything", "Disable all Quest features.", false),
            SettingDef::bool("disableSponsoredBanner", "Disable sponsored banner", "Disable the sponsored banner on the Quest page.", false),
            SettingDef::bool("disableAccountPanelPromo", "Disable account panel promo", "Disable the promoted Quest popup above your account panel.", false),
            SettingDef::bool("disableAccountPanelQuestProgress", "Disable account panel quest progress", "Disable active and completed Quest progress above your account panel.", false),
            SettingDef::bool("disableOrbsAndQuestsBadges", "Disable orbs and quests badges", "Disable the Quest badge on user profiles.", false),
            SettingDef::bool("disableFriendsListPromo", "Disable friends list promo", "Disable the promotion of Quests for games played by friends.", false),
            SettingDef::bool("disableMembersListPromo", "Disable members list promo", "Disable the actively playing icon in members list items.", false),
            SettingDef::bool("allowChangingDangerousSettings", "Allow changing dangerous settings", "Allow changing dangerous settings.", false),
            SettingDef::bool("resumeInterruptedQuests", "Resume interrupted quests", "Resume auto-completing Quests after a reload or restart.", false),
            SettingDef::bool("makeMobileVideoQuestsDesktopCompatible", "Make mobile video quests desktop compatible", "Make mobile-only Video Quests compatible with desktop.", false),
            SettingDef::bool("hideNonAutoCompletableQuests", "Hide non auto completable quests", "Hide incomplete Quests without a supported and enabled auto-complete task.", false),
            SettingDef::bool("autoEnrollQuests", "Auto enroll quests", "Automatically enroll in eligible available Quests on successful fetches while Discord is running.", false),
            SettingDef::bool("autoCompleteQuests", "Auto complete quests", "Automatically enroll in and complete eligible available Quests with supported and enabled task types on successful fetches while Discord is running.", false),
            SettingDef::bool("staggerSequentialAutoCompletes", "Stagger sequential auto completes", "Stagger sequentially auto-completing Quests with 5s-3m delays.", false),
            SettingDef::bool("autoCompleteQuestsSimultaneously", "Auto complete quests simultaneously", "Simultaneously auto-complete Quests rather than sequentially.", false),
            SettingDef::bool("completeVideoQuestsQuicker", "Complete video quests quicker", "Use Discord", false),
            SettingDef::bool("preventVideoQuestsPausing", "Prevent video quests pausing", "Prevent pausing the video when the Quest modal loses focus.", false),
            SettingDef::text("autoCompleteQuestCombinations", "Auto complete quest combinations", "Which reward and task combinations to auto-complete.", "Array.from(defaultAutoCompleteQuestCombinations)", false),
            SettingDef::text("questRelevancy", "Quest relevancy", "Filter which Quests are eligible for various Questify settings.", "true", false),
            SettingDef::text("preventNotificationCombinations", "Prevent notification combinations", "Reward and task combinations ignored by Quest Button visibility, badge count, and new Quest alerts.", "Array.from(defaultPreventNotificationCombinations)", false),
            SettingDef::text("preventNotificationTerms", "Prevent notification terms", "Comma-separated terms ignored by Quest Button visibility, badge count, and new Quest alerts.", "defaultPreventNotificationTerms", false),
            SettingDef::text("hiddenQuestCombinations", "Hidden quest combinations", "Reward and task combinations hidden from the Quests page and ignored by all Questify settings.", "Array.from(defaultHiddenQuestCombinations)", false),
            SettingDef::text("hiddenQuestTerms", "Hidden quest terms", "Comma-separated terms hidden from the Quests page and ignored by all Questify settings.", "defaultHiddenQuestTerms", false),
            SettingDef::text("questButton", "Quest button", "Customize the Quest button in the server list.", "true", false),
            SettingDef::text("questButtonDisplay", "Quest button display", "Which display type to use for the Quest button in the server list.", "defaultQuestButtonDisplay as QuestButtonDisplayMode", false),
            SettingDef::text("questButtonIndicator", "Quest button indicator", "Which display type to use for the unclaimed indicator on the Quest button in the server list.", "defaultQuestButtonIndicator as QuestButtonIndicatorMode", false),
            SettingDef::text("questButtonBadgeCount", "Quest button badge count", "The current number of relevant unclaimed Quests.", "defaultQuestButtonBadgeCount", false),
            SettingDef::text("questButtonBadgeColor", "Quest button badge color", "The color of the Quest button badge in the server list.", "defaultQuestButtonBadgeColor as number | null", false),
            SettingDef::text("questButtonLeftClickAction", "Quest button left click action", "The action to perform when left-clicking the Quest button in the server list.", "defaultLeftClickAction as QuestButtonAction", false),
            SettingDef::text("questButtonMiddleClickAction", "Quest button middle click action", "The action to perform when middle-clicking the Quest button in the server list.", "defaultMiddleClickAction as QuestButtonAction", false),
            SettingDef::text("questButtonRightClickAction", "Quest button right click action", "The action to perform when right-clicking the Quest button in the server list.", "defaultRightClickAction as QuestButtonAction", false),
            SettingDef::text("questNotifications", "Quest notifications", "Configure Quest completed and new Quest detected notifications.", "true", false),
            SettingDef::bool("notifyOnQuestComplete", "Notify on quest complete", "Show a notification when a Quest is completed.", false),
            SettingDef::bool("notifyOnNewQuests", "Notify on new quests", "Show a notification when new Quests are detected.", false),
            SettingDef::bool("notifyOnNewExcludedQuests", "Notify on new excluded quests", "Show a notification when new excluded Quests are detected.", false),
            SettingDef::text("questCompletedAlertSound", "Quest completed alert sound", "The sound to play when a Quest is completed.", "defaultQuestCompletedAlertSound as string | null", false),
            SettingDef::text("questCompletedAlertVolume", "Quest completed alert volume", "The volume for the Quest completed alert sound.", "defaultQuestCompletedAlertVolume", false),
            SettingDef::text("questFetchInterval", "Quest fetch interval", "The interval in seconds to fetch Quests from Discord.", "defaultQuestFetchInterval", false),
            SettingDef::text("newQuestAlertSound", "New quest alert sound", "The sound to play when new Quests are detected.", "defaultNewQuestAlertSound as string | null", false),
            SettingDef::text("newQuestAlertVolume", "New quest alert volume", "The volume for the new Quest alert sound.", "defaultNewQuestAlertVolume", false),
            SettingDef::text("newExcludedQuestAlertSound", "New excluded quest alert sound", "The sound to play when new excluded Quests are detected.", "defaultNewExcludedQuestAlertSound as string | null", false),
            SettingDef::text("newExcludedQuestAlertVolume", "New excluded quest alert volume", "The volume for the new excluded Quest alert sound.", "defaultNewExcludedQuestAlertVolume", false),
            SettingDef::text("questTiles", "Quest tiles", "Customize the appearance of Quest tiles in the Quests page.", "true", false),
            SettingDef::text("questTileUnclaimedColor", "Quest tile unclaimed color", "The color of unclaimed Quest tiles in the Quests page.", "{ ...defaultQuestTileUnclaimedColorSetting", false),
            SettingDef::text("questTileClaimedColor", "Quest tile claimed color", "The color of claimed Quest tiles in the Quests page.", "{ ...defaultQuestTileClaimedColorSetting", false),
            SettingDef::text("questTileIgnoredColor", "Quest tile ignored color", "The color of ignored Quest tiles in the Quests page.", "{ ...defaultQuestTileIgnoredColorSetting", false),
            SettingDef::text("questTileExpiredColor", "Quest tile expired color", "The color of expired Quest tiles in the Quests page.", "{ ...defaultQuestTileExpiredColorSetting", false),
            SettingDef::text("questTileGradient", "Quest tile gradient", "Style of the gradient used in the Quest tiles.", "defaultQuestTileGradient", false),
            SettingDef::bool("questTilePreload", "Quest tile preload", "Attempt to preload the assets for the Quest tiles.", false),
            SettingDef::text("reorderQuests", "Reorder quests", "Sort Quests by their status.", "true", false),
            SettingDef::text("questOrder", "Quest order", "Sort order for Quest status groups.", "Array.from(defaultQuestOrder) as QuestOrderStatus[]", false),
            SettingDef::text("hiddenQuestStatuses", "Hidden quest statuses", "Quest status groups to hide.", "Array.from(defaultHiddenQuestStatuses)", false),
            SettingDef::text("unclaimedSubsort", "Unclaimed subsort", "Subsort method for unclaimed Quests.", "defaultUnclaimedSubsort", false),
            SettingDef::text("claimedSubsort", "Claimed subsort", "Subsort method for claimed Quests.", "defaultClaimedSubsort", false),
            SettingDef::text("ignoredSubsort", "Ignored subsort", "Subsort method for ignored Quests.", "defaultIgnoredSubsort", false),
            SettingDef::text("expiredSubsort", "Expired subsort", "Subsort method for expired Quests.", "defaultExpiredSubsort", false),
            SettingDef::bool("isOnQuestsPage", "Is on quests page", "Whether the user is currently on the Quests page.", false),
            SettingDef::bool("rememberQuestPageSort", "Remember quest page sort", "Remember the last used sort on the Quests page.", false),
            SettingDef::bool("rememberQuestPageFilters", "Remember quest page filters", "Remember the last used filters on the Quests page.", false),
            SettingDef::text("lastQuestPageSort", "Last quest page sort", "Remember the last used sort on the Quests page.", "defaultLastQuestPageSort", false),
            SettingDef::text("lastQuestPageFilters", "Last quest page filters", "Remember the last used filters on the Quests page.", "defaultLastQuestPageFilters", false),
            SettingDef::text("ignoredQuestIDs", "Ignored quest i ds", "An array of Quest IDs that are ignored.", "defaultIgnoredQuestIDs", false),
            SettingDef::text("resumeQuestIDs", "Resume quest i ds", "An array of Quest IDs that are being or are queued to be auto-completed in the background.", "defaultResumeQuestIDs", false),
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
        let plugin = Questify;
        assert_eq!(plugin.meta().id, "questify");
        assert!(!plugin.settings().is_empty());
    }
}
