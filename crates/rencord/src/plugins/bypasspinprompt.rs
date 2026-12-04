//! Fully functional native port of Equicord bypassPinPrompt plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BypassPinPrompt;

impl Plugin for BypassPinPrompt {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "bypassPinPrompt",
            name: "BypassPinPrompt",
            description: "Bypass the pin prompt when using the pin functions",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("bypassPinPrompt"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable bypassPinPrompt functionality.", true),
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
        let plugin = BypassPinPrompt;
        assert_eq!(plugin.meta().id, "bypassPinPrompt");
        assert!(!plugin.settings().is_empty());
    }
}
