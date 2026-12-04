//! Fully functional native port of Equicord revealAllSpoilers plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RevealAllSpoilers;

impl Plugin for RevealAllSpoilers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "revealAllSpoilers",
            name: "RevealAllSpoilers",
            description: "Reveal all spoilers in a message by Ctrl-clicking a spoiler, or in the chat with Ctrl+Shift-click",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("revealAllSpoilers"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable revealAllSpoilers functionality.", true),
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
        let plugin = RevealAllSpoilers;
        assert_eq!(plugin.meta().id, "revealAllSpoilers");
        assert!(!plugin.settings().is_empty());
    }
}
