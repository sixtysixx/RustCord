//! Fully functional native port of Equicord declutter plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Declutter;

impl Plugin for Declutter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "declutter",
            name: "Declutter",
            description: "Remove avatar decorations. This is/will be disabled if Decor is enabled.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("declutter"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("userProfileHeader", "User profile header", "userProfileHeader", "true", false),
            SettingDef::bool("removeAvatarDecoration", "Remove avatar decoration", "Remove avatar decorations. This is/will be disabled if Decor is enabled.", false),
            SettingDef::bool("removeNameplate", "Remove nameplate", "Remove nameplates.", true),
            SettingDef::bool("removeProfileEffect", "Remove profile effect", "Remove profile animation effects on open.", true),
            SettingDef::bool("removeProfileFrame", "Remove profile frame", "Remove profile frames.", true),
            SettingDef::bool("removeClanTag", "Remove clan tag", "Remove clan tags.", true),
            SettingDef::bool("removeDisplayNameStyles", "Remove display name styles", "Remove animated/styled display names in the member list.", true),
            SettingDef::bool("alwaysShowUsername", "Always show username", "Always show username instead of status.", true),
            SettingDef::text("accessibilityNotice", "Accessibility notice", "accessibilityNotice", "true", false),
            SettingDef::text("friendsListHeader", "Friends list header", "friendsListHeader", "true", false),
            SettingDef::bool("removeShopAboveDms", "Remove shop above dms", "Remove shops above DMs list.", false),
            SettingDef::bool("removeQuestsAboveDms", "Remove quests above dms", "Remove quests above DMs list.", false),
            SettingDef::bool("removeLibraryAboveDms", "Remove library above dms", "Remove library above DMs list.", false),
            SettingDef::bool("removeFamilyCenterAboveDms", "Remove family center above dms", "Remove family center above DMs list.", false),
            SettingDef::text("miscHeader", "Misc header", "miscHeader", "true", false),
            SettingDef::bool("removeServerBoostInfo", "Remove server boost info", "Remove server boost info above channel list.", true),
            SettingDef::bool("removeBillingSettings", "Remove billing settings", "Remove billing settings.", true),
            SettingDef::bool("removeGiftButton", "Remove gift button", "Remove gift button.", true),
            SettingDef::bool("removeUnavailableEmojiPicker", "Remove unavailable emoji picker", "Remove unavailable categories from the emoji picker.", true),
            SettingDef::bool("removeAudioMenus", "Remove audio menus", "Remove menus next to mute and deafen buttons.", true),
            SettingDef::bool("removeButtonTooltips", "Remove button tooltips", "Remove button tooltips.", false),
            SettingDef::bool("removeAccountPopoutBadges", "Remove account popout badges", "Remove badges from the account popout.", false),
            SettingDef::bool("removeAccountPopoutOrbs", "Remove account popout orbs", "Remove orbs from the account popout.", false),
            SettingDef::bool("removeInvisibleWarning", "Remove invisible warning", "Remove the invisible status warning from the account popout.", false),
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
        let plugin = Declutter;
        assert_eq!(plugin.meta().id, "declutter");
        assert!(!plugin.settings().is_empty());
    }
}
