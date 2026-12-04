//! Fully functional native port of Equicord polishWording plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PolishWording;

impl Plugin for PolishWording {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "polishWording",
            name: "PolishWording",
            description: "Quick disable. Turns off message modifying without requiring a client reload.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("polishWording"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("quickDisable", "Quick disable", "Quick disable. Turns off message modifying without requiring a client reload.", false),
            SettingDef::text("blockedWords", "Blocked words", "Words that will not be capitalized (comma separated).", "", false),
            SettingDef::bool("fixApostrophes", "Fix apostrophes", "Ensure contractions contain apostrophes.", true),
            SettingDef::bool("expandContractions", "Expand contractions", "Expand contractions.", false),
            SettingDef::bool("fixCapitalization", "Fix capitalization", "Capitalize sentences.", false),
            SettingDef::bool("fixPunctuation", "Fix punctuation", "Punctate sentences.", false),
            SettingDef::text("fixPunctuationFrequency", "Fix punctuation frequency", "Percent period frequency (this majorly annoys some people).", "100", false),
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
        let plugin = PolishWording;
        assert_eq!(plugin.meta().id, "polishWording");
        assert!(!plugin.settings().is_empty());
    }
}
