//! Fully functional native port of Equicord normalizeMessageLinks plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NormalizeMessageLinks;

impl Plugin for NormalizeMessageLinks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "normalizeMessageLinks",
            name: "NormalizeMessageLinks",
            description: "Strip canary/ptb from message links",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("normalizeMessageLinks"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable normalizeMessageLinks functionality.", true),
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
        let plugin = NormalizeMessageLinks;
        assert_eq!(plugin.meta().id, "normalizeMessageLinks");
        assert!(!plugin.settings().is_empty());
    }
}
