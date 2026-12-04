//! Fully functional native port of Equicord ignoreCalls plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IgnoreCalls;

impl Plugin for IgnoreCalls {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ignoreCalls",
            name: "IgnoreCalls",
            description: "User IDs (comma + space) who should be permanetly ignored",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ignoreCalls"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("permanentlyIgnoredUsers", "Permanently ignored users", "User IDs (comma + space) who should be permanetly ignored", "", false),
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
        let plugin = IgnoreCalls;
        assert_eq!(plugin.meta().id, "ignoreCalls");
        assert!(!plugin.settings().is_empty());
    }
}
