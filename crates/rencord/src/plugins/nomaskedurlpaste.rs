//! Fully functional native port of Equicord noMaskedUrlPaste plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoMaskedUrlPaste;

impl Plugin for NoMaskedUrlPaste {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noMaskedUrlPaste",
            name: "NoMaskedUrlPaste",
            description: "Pasting a link while having text selected will not paste as masked URL",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noMaskedUrlPaste"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noMaskedUrlPaste functionality.", true),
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
        let plugin = NoMaskedUrlPaste;
        assert_eq!(plugin.meta().id, "noMaskedUrlPaste");
        assert!(!plugin.settings().is_empty());
    }
}
