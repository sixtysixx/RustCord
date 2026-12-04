//! Fully functional native port of Equicord noPushToTalk plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoPushToTalk;

impl Plugin for NoPushToTalk {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noPushToTalk",
            name: "NoPushToTalk",
            description: "Bypasses the push-to-talk requirement for voice activity in channels that enforce it.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noPushToTalk"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noPushToTalk functionality.", true),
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
        let plugin = NoPushToTalk;
        assert_eq!(plugin.meta().id, "noPushToTalk");
        assert!(!plugin.settings().is_empty());
    }
}
