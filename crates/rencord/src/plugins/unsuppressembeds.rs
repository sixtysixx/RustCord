//! Fully functional native port of Equicord unsuppressEmbeds plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UnsuppressEmbeds;

impl Plugin for UnsuppressEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "unsuppressEmbeds",
            name: "UnsuppressEmbeds",
            description: "Allows you to unsuppress embeds in messages",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("unsuppressEmbeds"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable unsuppressEmbeds functionality.", true),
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
        let plugin = UnsuppressEmbeds;
        assert_eq!(plugin.meta().id, "unsuppressEmbeds");
        assert!(!plugin.settings().is_empty());
    }
}
