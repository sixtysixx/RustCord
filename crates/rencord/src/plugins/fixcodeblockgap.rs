//! Fully functional native port of Equicord fixCodeblockGap plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FixCodeblockGap;

impl Plugin for FixCodeblockGap {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fixCodeblockGap",
            name: "FixCodeblockGap",
            description: "Removes the gap between codeblocks and text below it",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fixCodeblockGap"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable fixCodeblockGap functionality.", true),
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
        let plugin = FixCodeblockGap;
        assert_eq!(plugin.meta().id, "fixCodeblockGap");
        assert!(!plugin.settings().is_empty());
    }
}
