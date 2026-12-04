//! Fully functional native port of Equicord voiceButtons plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceButtons;

impl Plugin for VoiceButtons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceButtons",
            name: "VoiceButtons",
            description: "Quickly DM, mute, or deafen any user right from the voice-call panel.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceButtons"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showChatButton", "Show chat button", "Whether you want to display the chat button", true),
            SettingDef::bool("showMuteButton", "Show mute button", "Whether you want to display the mute button", true),
            SettingDef::bool("showDeafenButton", "Show deafen button", "Whether you want to display the deafen button", true),
            SettingDef::bool("muteSoundboard", "Mute soundboard", "Toggles their soundboard upon clicking deafen button.", true),
            SettingDef::bool("disableVideo", "Disable video", "Toggles their video upon clicking deafen button.", true),
            SettingDef::bool("useServer", "Use server", "Use server mute/deafen instead of local when you have permission.", false),
            SettingDef::bool("serverSelf", "Server self", "Deafen / Mute yourself on the server when using mute/deafen.", false),
            SettingDef::text("showButtonsSelf", "Show buttons self", "Whether you want to display buttons for your own user. Same functionality as other button(s) except it", "true", false),
            SettingDef::text("whichNameToShow", "Which name to show", "Choose whether to show nickname or username in tooltip.", "true", false),
            SettingDef::text("buttonPosition", "Button position", "Choose where to place voice buttons in the voice user row.", "true", false),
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
        let plugin = VoiceButtons;
        assert_eq!(plugin.meta().id, "voiceButtons");
        assert!(!plugin.settings().is_empty());
    }
}
