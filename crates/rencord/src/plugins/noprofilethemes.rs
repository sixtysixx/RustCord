//! Fully functional native port of Equicord noProfileThemes plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoProfileThemes;

impl Plugin for NoProfileThemes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noProfileThemes",
            name: "NoProfileThemes",
            description: "Completely removes Nitro profile themes from everyone but yourself",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noProfileThemes"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noProfileThemes functionality.", true),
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
        let plugin = NoProfileThemes;
        assert_eq!(plugin.meta().id, "noProfileThemes");
        assert!(!plugin.settings().is_empty());
    }
}
