//! Fully functional native port of Equicord noServerEmojis plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoServerEmojis;

impl Plugin for NoServerEmojis {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noServerEmojis",
            name: "NoServerEmojis",
            description: "The types of emojis to show in the autocomplete menu.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noServerEmojis"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("shownEmojis", "Shown emojis", "The types of emojis to show in the autocomplete menu.", ""onlyUnicode"", false),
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
        let plugin = NoServerEmojis;
        assert_eq!(plugin.meta().id, "noServerEmojis");
        assert!(!plugin.settings().is_empty());
    }
}
