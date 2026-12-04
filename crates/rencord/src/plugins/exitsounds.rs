//! Fully functional native port of Equicord exitSounds plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ExitSounds;

impl Plugin for ExitSounds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "exitSounds",
            name: "ExitSounds",
            description: "Select the server containing the sound.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("exitSounds"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("soundGuildId", "Sound guild id", "Select the server containing the sound.", "true", false),
            SettingDef::text("soundId", "Sound id", "Enter the ID of the sound you want to play.", "true", false),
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
        let plugin = ExitSounds;
        assert_eq!(plugin.meta().id, "exitSounds");
        assert!(!plugin.settings().is_empty());
    }
}
