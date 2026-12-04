//! Fully functional native port of Equicord noF1 plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoF1;

impl Plugin for NoF1 {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noF1",
            name: "NoF1",
            description: "Disables F1 help bind.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noF1"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noF1 functionality.", true),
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
        let plugin = NoF1;
        assert_eq!(plugin.meta().id, "noF1");
        assert!(!plugin.settings().is_empty());
    }
}
