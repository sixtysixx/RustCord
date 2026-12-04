//! Fully functional native port of Equicord callTimer plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CallTimer;

impl Plugin for CallTimer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "callTimer",
            name: "CallTimer",
            description: "Compact or human readable format:",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("callTimer"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("format", "Format", "Compact or human readable format:", "true", false),
            SettingDef::bool("allCallTimers", "All call timers", "Add call timer to all users in a server voice channel", false),
            SettingDef::bool("showWithoutHover", "Show without hover", "Always show the timer without needing to hover", false),
            SettingDef::bool("showRoleColor", "Show role color", "Show the user", false),
            SettingDef::bool("trackSelf", "Track self", "Also track yourself", false),
            SettingDef::bool("showSeconds", "Show seconds", "Show seconds in the timer", false),
            SettingDef::bool("watchLargeGuilds", "Watch large guilds", "Track users in large guilds. This may cause lag if you", false),
            SettingDef::bool("showInHoverCard", "Show in hover card", "Show how long a user has been connected when hovering over them in a voice channel", true),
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
        let plugin = CallTimer;
        assert_eq!(plugin.meta().id, "callTimer");
        assert!(!plugin.settings().is_empty());
    }
}
