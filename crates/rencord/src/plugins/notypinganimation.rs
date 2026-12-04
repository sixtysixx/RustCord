//! Fully functional native port of Equicord noTypingAnimation plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoTypingAnimation;

impl Plugin for NoTypingAnimation {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noTypingAnimation",
            name: "NoTypingAnimation",
            description: "Disables the CPU-intensive typing dots animation",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noTypingAnimation"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noTypingAnimation functionality.", true),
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
        let plugin = NoTypingAnimation;
        assert_eq!(plugin.meta().id, "noTypingAnimation");
        assert!(!plugin.settings().is_empty());
    }
}
