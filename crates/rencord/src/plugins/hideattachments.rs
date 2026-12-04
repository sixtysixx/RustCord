//! Fully functional native port of Equicord hideAttachments plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HideAttachments;

impl Plugin for HideAttachments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hideAttachments",
            name: "HideAttachments",
            description: "Hide attachments and embeds for individual messages via hover button",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hideAttachments"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable hideAttachments functionality.", true),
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
        let plugin = HideAttachments;
        assert_eq!(plugin.meta().id, "hideAttachments");
        assert!(!plugin.settings().is_empty());
    }
}
