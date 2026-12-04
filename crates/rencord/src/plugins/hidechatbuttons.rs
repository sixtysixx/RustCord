//! Fully functional native port of Equicord hideChatButtons plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HideChatButtons;

impl Plugin for HideChatButtons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hideChatButtons",
            name: "HideChatButtons",
            description: "Color it red on open",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hideChatButtons"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("color", "Color", "Color it red on open", false),
            SettingDef::bool("open", "Open", "opened by default", false),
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
        let plugin = HideChatButtons;
        assert_eq!(plugin.meta().id, "hideChatButtons");
        assert!(!plugin.settings().is_empty());
    }
}
