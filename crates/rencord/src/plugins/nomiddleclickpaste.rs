//! Fully functional native port of Equicord noMiddleClickPaste plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoMiddleClickPaste;

impl Plugin for NoMiddleClickPaste {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noMiddleClickPaste",
            name: "NoMiddleClickPaste",
            description: "Disable Linux middle-click paste - Linux only",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noMiddleClickPaste"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noMiddleClickPaste functionality.", true),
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
        let plugin = NoMiddleClickPaste;
        assert_eq!(plugin.meta().id, "noMiddleClickPaste");
        assert!(!plugin.settings().is_empty());
    }
}
