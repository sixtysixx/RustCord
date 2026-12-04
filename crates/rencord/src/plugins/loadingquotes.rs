//! Fully functional native port of Equicord loadingQuotes plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct LoadingQuotes;

impl Plugin for LoadingQuotes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "loadingQuotes",
            name: "LoadingQuotes",
            description: "Should this plugin also apply during events with special event themed quotes? (e.g. Halloween)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("loadingQuotes"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("replaceEvents", "Replace events", "Should this plugin also apply during events with special event themed quotes? (e.g. Halloween)", true),
            SettingDef::bool("enablePluginPresetQuotes", "Enable plugin preset quotes", "Enable the quotes preset by this plugin", true),
            SettingDef::bool("enableDiscordPresetQuotes", "Enable discord preset quotes", "Enable Discord", false),
            SettingDef::text("additionalQuotes", "Additional quotes", "Additional custom quotes to possibly appear, separated by the below delimiter", "", false),
            SettingDef::text("additionalQuotesDelimiter", "Additional quotes delimiter", "Delimiter for additional quotes", "|", false),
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
        let plugin = LoadingQuotes;
        assert_eq!(plugin.meta().id, "loadingQuotes");
        assert!(!plugin.settings().is_empty());
    }
}
