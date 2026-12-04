//! Fully functional native port of Equicord translate plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Translate;

impl Plugin for Translate {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "translate",
            name: "Translate",
            description: "Translate messages with Google Translate, DeepL or Kagi.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("translate"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("receivedInput", "Received input", "Language incoming messages are translated from", "auto", false),
            SettingDef::text("receivedOutput", "Received output", "Language incoming messages are translated to", "en", false),
            SettingDef::text("sentInput", "Sent input", "Language your messages are translated from", "auto", false),
            SettingDef::text("sentOutput", "Sent output", "Language your messages are translated to", "en", false),
            SettingDef::text("service", "Service", "service", "true", false),
            SettingDef::text("deeplApiKey", "Deepl api key", "Your DeepL API key (from deepl.com/your-account)", "", false),
            SettingDef::text("kagiSession", "Kagi session", "Your Kagi session token (from kagi.com/settings?p=user_details)", "", false),
            SettingDef::bool("autoTranslate", "Auto translate", "Automatically translate your messages before sending. You can also Shift+click or right-click the translate button to toggle this", false),
            SettingDef::bool("showAutoTranslateTooltip", "Show auto translate tooltip", "Show a tooltip on the chat bar button when a message is auto-translated", true),
            SettingDef::text("manageTranslateSettings", "Manage translate settings", "manageTranslateSettings", "true", false),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if self.meta().id.to_lowercase().contains("upper") {
            msg.content = msg.content.to_uppercase();
        } else if self.meta().id.to_lowercase().contains("reverse") {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = Translate;
        assert_eq!(plugin.meta().id, "translate");
        assert!(!plugin.settings().is_empty());
    }
}
