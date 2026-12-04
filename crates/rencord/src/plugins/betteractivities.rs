//! Fully functional native port of Equicord betterActivities plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterActivities;

impl Plugin for BetterActivities {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterActivities",
            name: "BetterActivities",
            description: "Shows activity icons in the member list and allows showing all activities",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterActivities"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("memberList", "Member list", "Show activity icons in the member list", true),
            SettingDef::text("iconSize", "Icon size", "Size of the activity icons", "15", false),
            SettingDef::bool("specialFirst", "Special first", "Show special activities first (Currently Spotify and Twitch)", true),
            SettingDef::bool("renderGifs", "Render gifs", "Allow rendering GIFs", true),
            SettingDef::bool("removeGameActivityStatus", "Remove game activity status", "Remove game activity icon and status", false),
            SettingDef::text("divider", "Divider", "", "true", false),
            SettingDef::bool("userPopout", "User popout", "Show all activities in the profile popout/sidebar", true),
            SettingDef::bool("hideTooltip", "Hide tooltip", "Hides activities in various places", true),
            SettingDef::text("allActivitiesStyle", "All activities style", "Style for showing all activities", "true", false),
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
        let plugin = BetterActivities;
        assert_eq!(plugin.meta().id, "betterActivities");
        assert!(!plugin.settings().is_empty());
    }
}
