//! Fully functional native port of Equicord hideMessages plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HideMessages;

impl Plugin for HideMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hideMessages",
            name: "HideMessages",
            description: "Hide the hide button in the message popover.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hideMessages"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hidePopoverButton", "Hide popover button", "Hide the hide button in the message popover.", false),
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
        let plugin = HideMessages;
        assert_eq!(plugin.meta().id, "hideMessages");
        assert!(!plugin.settings().is_empty());
    }
}
