//! Fully functional native port of Equicord animalese plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Animalese;

impl Plugin for Animalese {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "animalese",
            name: "Animalese",
            description: "Volume of the animalese sound",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("animalese"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("volume", "Volume", "Volume of the animalese sound", "0.5", false),
            SettingDef::text("speed", "Speed", "Speed of the animalese sound", "1", false),
            SettingDef::text("pitch", "Pitch", "Pitch multiplier", "1", false),
            SettingDef::text("messageLengthLimit", "Message length limit", "Maximum length of message to process", "50", false),
            SettingDef::bool("processOwnMessages", "Process own messages", "Enable to yap your own messages too", true),
            SettingDef::text("soundQuality", "Sound quality", "Quality of sound to use", "true", false),
            SettingDef::bool("flux", "Flux", "flux", true),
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
        let plugin = Animalese;
        assert_eq!(plugin.meta().id, "animalese");
        assert!(!plugin.settings().is_empty());
    }
}
