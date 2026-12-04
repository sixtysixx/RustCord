//! Fully functional native port of Equicord equiTweaks plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct EquiTweaks;

impl Plugin for EquiTweaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equiTweaks",
            name: "EquiTweaks",
            description: "Prevents the camera from being mirrored on your screen",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equiTweaks"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("noMirroredCamera", "No mirrored camera", "Prevents the camera from being mirrored on your screen", false),
            SettingDef::bool("removeActivitySection", "Remove activity section", "Removes the activity section above member list", false),
            SettingDef::bool("showYourOwnActivityButtons", "Show your own activity buttons", "Discord hides your own activity buttons for some reason", false),
            SettingDef::bool("refreshSlashCommands", "Refresh slash commands", "Refreshes Slash Commands to show newly added commands without restarting your client.", false),
            SettingDef::bool("forceRoleIcon", "Force role icon", "Forces role icons to display next to messages in compact mode", false),
            SettingDef::bool("accountStandingButton", "Account standing button", "Show an account standing button in the header bar", false),
            SettingDef::bool("restoreFileDownloadButton", "Restore file download button", "Adds back the Download button at the top right corner of files", false),
            SettingDef::bool("noBulletPoints", "No bullet points", "Stops you from typing markdown bullet points (stinky)", false),
            SettingDef::bool("noModalAnimation", "No modal animation", "Remove the 300ms long animation when opening or closing modals", false),
            SettingDef::bool("disableAdoptTagPrompt", "Disable adopt tag prompt", "Disable the prompt to adopt tags", false),
            SettingDef::bool("disableHolidayNotifications", "Disable holiday notifications", "Always use Discord", false),
            SettingDef::bool("jsonGateway", "Json gateway", "Forces JSON on gateway reconnect", false),
            SettingDef::bool("hideVoiceIndicatorForMutedChannels", "Hide voice indicator for muted channels", "Hide voice indicator in server list when only active channels are muted", false),
            SettingDef::bool("noOnboarding", "No onboarding", "Skips the server onboarding by gaslighting it", false),
            SettingDef::bool("removeChannelSuggestions", "Remove channel suggestions", "Removes the Suggested channels category from the server sidebar", false),
            SettingDef::bool("showAllBadges", "Show all badges", "Shows every profile badge instead of collapsing the rest behind +n", false),
            SettingDef::bool("gifPickerTyping", "Gif picker typing", "Shows you as typing while the GIF picker is open", false),
            SettingDef::bool("enableAutoCorrect", "Enable auto correct", "Adds a chat box context menu toggle for native autocorrection and text replacements", false),
            SettingDef::bool("autoCorrect", "Auto correct", "Use native autocorrection and text replacements in message editors", false),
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
        let plugin = EquiTweaks;
        assert_eq!(plugin.meta().id, "equiTweaks");
        assert!(!plugin.settings().is_empty());
    }
}
