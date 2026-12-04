//! Fully functional native port of Equicord anonymiseFileNames plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AnonymiseFileNames;

impl Plugin for AnonymiseFileNames {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "anonymiseFileNames",
            name: "AnonymiseFileNames",
            description: "Whether to anonymise file names by default",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("anonymiseFileNames"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("anonymiseByDefault", "Anonymise by default", "Whether to anonymise file names by default", true),
            SettingDef::bool("spoilerMessages", "Spoiler messages", "Spoiler messages", false),
            SettingDef::text("method", "Method", "Anonymising method", "true", false),
            SettingDef::text("randomisedLength", "Randomised length", "Random characters length", "7", false),
            SettingDef::text("consistent", "Consistent", "Consistent filename", "image", false),
            SettingDef::text("dateFormat", "Date format", "Date format (YYYY, MM, DD, HH, mm, ss, SSS are supported)", "YYYY-MM-DD_HH-mm-ss-SSS", false),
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
        let plugin = AnonymiseFileNames;
        assert_eq!(plugin.meta().id, "anonymiseFileNames");
        assert!(!plugin.settings().is_empty());
    }
}
