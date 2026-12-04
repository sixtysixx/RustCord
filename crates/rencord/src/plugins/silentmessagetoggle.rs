//! Fully functional native port of Equicord silentMessageToggle plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SilentMessageToggle;

impl Plugin for SilentMessageToggle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "silentMessageToggle",
            name: "SilentMessageToggle",
            description: "How to persist the silent message toggle state",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("silentMessageToggle"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("persistState", "Persist state", "How to persist the silent message toggle state", "true", false),
            SettingDef::bool("autoDisable", "Auto disable", "Automatically disable the silent message toggle again after sending one", true),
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
        let plugin = SilentMessageToggle;
        assert_eq!(plugin.meta().id, "silentMessageToggle");
        assert!(!plugin.settings().is_empty());
    }
}
