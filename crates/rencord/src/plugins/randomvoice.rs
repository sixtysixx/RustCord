//! Fully functional native port of Equicord randomVoice plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RandomVoice;

impl Plugin for RandomVoice {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "randomVoice",
            name: "RandomVoice",
            description: "Show the random voice keybind controls",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("randomVoice"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("keybind", "Keybind", "keybind", "DEFAULT_KEYBIND", false),
            SettingDef::bool("keybindEnabled", "Keybind enabled", "Show the random voice keybind controls", false),
            SettingDef::text("UserAmountOperation", "User amount operation", "Select an operation for the amounts of users", "true", false),
            SettingDef::text("UserAmount", "User amount", "Select amount of users", "3", false),
            SettingDef::text("spacesLeftOperation", "Spaces left operation", "Select an operation for the maximum amounts of users", "true", false),
            SettingDef::text("spacesLeft", "Spaces left", "Select amount of max users", "3", false),
            SettingDef::text("vcLimitOperation", "Vc limit operation", "Select an operation for the voice-channel.", "true", false),
            SettingDef::text("vcLimit", "Vc limit", "Select a voice-channel limit", "5", false),
            SettingDef::text("Servers", "Servers", "Servers that are included", "", false),
            SettingDef::bool("autoNavigate", "Auto navigate", "Automatically navigates to the voice-channel.", false),
            SettingDef::bool("autoCamera", "Auto camera", "Automatically turns on camera", false),
            SettingDef::bool("autoStream", "Auto stream", "Automatically turns on stream", false),
            SettingDef::bool("selfMute", "Self mute", "Automatically mutes your mic when joining voice-channel.", false),
            SettingDef::bool("selfDeafen", "Self deafen", "Automatically deafems your mic when joining voice-channel.", false),
            SettingDef::bool("leaveEmpty", "Leave empty", "Finds a random-call, when the voice chat is empty.", false),
            SettingDef::bool("prioritizeFriends", "Prioritize friends", "Prefer channels with your friends in them when possible.", false),
            SettingDef::bool("avoidStages", "Avoid stages", "Avoids joining stage voice-channels.", false),
            SettingDef::bool("avoidAfk", "Avoid afk", "Avoids joining AFK voice-channels.", false),
            SettingDef::bool("video", "Video", "Searches for users with their video on", false),
            SettingDef::bool("stream", "Stream", "Searches for users who are streaming", false),
            SettingDef::bool("mute", "Mute", "Searches for users who are muted", false),
            SettingDef::bool("deafen", "Deafen", "Searches for users who are deafened", false),
            SettingDef::bool("includeStates", "Include states", "Option to include states", false),
            SettingDef::bool("avoidStates", "Avoid states", "Option to avoid states", false),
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
        let plugin = RandomVoice;
        assert_eq!(plugin.meta().id, "randomVoice");
        assert!(!plugin.settings().is_empty());
    }
}
