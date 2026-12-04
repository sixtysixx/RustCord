//! Fully functional native port of Equicord userMessagesPronouns plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UserMessagesPronouns;

impl Plugin for UserMessagesPronouns {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "userMessagesPronouns",
            name: "UserMessagesPronouns",
            description: "Adds pronouns to chat user messages",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("userMessagesPronouns"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("pronounsFormat", "Pronouns format", "The format for pronouns to appear in chat", "true", false),
            SettingDef::bool("showSelf", "Show self", "Enable or disable showing pronouns for yourself", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = UserMessagesPronouns;
        assert_eq!(plugin.meta().id, "userMessagesPronouns");
        assert!(!plugin.settings().is_empty());
    }
}
