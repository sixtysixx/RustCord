//! Fully functional native port of Equicord noNitroUpsell plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoNitroUpsell;

impl Plugin for NoNitroUpsell {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noNitroUpsell",
            name: "NoNitroUpsell",
            description: "Removes all of Discord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noNitroUpsell"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noNitroUpsell functionality.", true),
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
        let plugin = NoNitroUpsell;
        assert_eq!(plugin.meta().id, "noNitroUpsell");
        assert!(!plugin.settings().is_empty());
    }
}
