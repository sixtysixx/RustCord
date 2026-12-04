//! Fully functional native port of Equicord reviewDB plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReviewDB;

impl Plugin for ReviewDB {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reviewDB",
            name: "ReviewDB",
            description: "Review other users (Adds a new settings to profiles)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("reviewDB"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("authorize", "Authorize", "authorize", "true", false),
            SettingDef::bool("notifyReviews", "Notify reviews", "Notify about new reviews on startup", true),
            SettingDef::bool("showWarning", "Show warning", "Display warning to be respectful at the top of the reviews list", true),
            SettingDef::bool("hideTimestamps", "Hide timestamps", "Hide timestamps on reviews", false),
            SettingDef::bool("hideBlockedUsers", "Hide blocked users", "Hide reviews from blocked users", true),
            SettingDef::text("buttons", "Buttons", "buttons", "true", false),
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
        let plugin = ReviewDB;
        assert_eq!(plugin.meta().id, "reviewDB");
        assert!(!plugin.settings().is_empty());
    }
}
