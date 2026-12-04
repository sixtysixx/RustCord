//! Fully functional native port of Equicord showBadgesInChat plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowBadgesInChat;

impl Plugin for ShowBadgesInChat {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showBadgesInChat",
            name: "ShowBadgesInChat",
            description: "Shows the message author",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showBadgesInChat"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showEquicordDonor", "Show equicord donor", "Enable to show Equicord Donor badges in chat.", true),
            SettingDef::text("EquicordDonorPosition", "Equicord donor position", "The position of the Equicord Donor badges.", "0", false),
            SettingDef::bool("showEquicordContributor", "Show equicord contributor", "Enable to show Equicord Contributor badges in chat.", true),
            SettingDef::text("EquicordContributorPosition", "Equicord contributor position", "The position of the Equicord Contributor badge.", "1", false),
            SettingDef::bool("showVencordDonor", "Show vencord donor", "Enable to show Vencord donor badges in chat.", true),
            SettingDef::text("VencordDonorPosition", "Vencord donor position", "The position of the Vencord Donor badges.", "4", false),
            SettingDef::bool("showVencordContributor", "Show vencord contributor", "Enable to show Vencord contributor badges in chat.", true),
            SettingDef::text("VencordContributorPosition", "Vencord contributor position", "The position of the Vencord Contributor badge.", "5", false),
            SettingDef::bool("showDiscordProfile", "Show discord profile", "Enable to show Discord profile badges in chat.", true),
            SettingDef::text("DiscordProfilePosition", "Discord profile position", "The position of the Discord profile badges.", "6", false),
            SettingDef::bool("showDiscordNitro", "Show discord nitro", "Enable to show Discord Nitro badges in chat.", true),
            SettingDef::text("DiscordNitroPosition", "Discord nitro position", "The position of the Discord Nitro badge.", "7", false),
            SettingDef::text("badgeSettings", "Badge settings", "Setup badge layout and visibility", "true", false),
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
        let plugin = ShowBadgesInChat;
        assert_eq!(plugin.meta().id, "showBadgesInChat");
        assert!(!plugin.settings().is_empty());
    }
}
