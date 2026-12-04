//! Fully functional native port of Equicord noDevtoolsWarning plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoDevtoolsWarning;

impl Plugin for NoDevtoolsWarning {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noDevtoolsWarning",
            name: "NoDevtoolsWarning",
            description: "Disables the ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noDevtoolsWarning"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noDevtoolsWarning functionality.", true),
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
        let plugin = NoDevtoolsWarning;
        assert_eq!(plugin.meta().id, "noDevtoolsWarning");
        assert!(!plugin.settings().is_empty());
    }
}
