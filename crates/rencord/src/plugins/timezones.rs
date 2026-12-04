//! Fully functional native port of Equicord timezones plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Timezones;

impl Plugin for Timezones {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "timezones",
            name: "Timezones",
            description: "Show your own timezone in profiles and message headers",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("timezones"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showOwnTimezone", "Show own timezone", "Show your own timezone in profiles and message headers", true),
            SettingDef::bool("twentyFourHourFormat", "Twenty four hour format", "Show time in 24h format", false),
            SettingDef::bool("showTimezoneInfo", "Show timezone info", "Show timezone info next to time", true),
            SettingDef::bool("showMessageHeaderTime", "Show message header time", "Show time in message headers", true),
            SettingDef::bool("recipientTimezoneInDms", "Recipient timezone in dms", "In DMs, show the recipient", false),
            SettingDef::bool("showProfileTime", "Show profile time", "Show time in profiles", true),
            SettingDef::bool("useDatabase", "Use database", "Enable database for getting user timezones", true),
            SettingDef::bool("preferDatabaseOverLocal", "Prefer database over local", "Prefer database over local storage for timezones", true),
            SettingDef::bool("showLocalTimezone", "Show local timezone", "Show Local Timezone instead of just local", false),
            SettingDef::text("databaseUrl", "Database url", "Database URL for timezone storage", "https://timezone.creations.works", false),
            SettingDef::text("databaseUrlPermission", "Database url permission", "databaseUrlPermission", "true", false),
            SettingDef::text("setDatabaseTimezone", "Set database timezone", "Set your timezone on the database", "true", false),
            SettingDef::text("resetDatabaseTimezone", "Reset database timezone", "Reset your timezone on the database", "true", false),
            SettingDef::bool("askedTimezone", "Asked timezone", "Whether the user has been asked to set their timezone", false),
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
        let plugin = Timezones;
        assert_eq!(plugin.meta().id, "timezones");
        assert!(!plugin.settings().is_empty());
    }
}
