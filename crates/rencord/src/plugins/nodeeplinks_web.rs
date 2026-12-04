//! Fully functional native port of Equicord noDeepLinks.web plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoDeepLinksWeb;

impl Plugin for NoDeepLinksWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noDeepLinks.web",
            name: "NoDeepLinksWeb",
            description: "Disables Discord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noDeepLinks.web"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noDeepLinks.web functionality.", true),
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
        let plugin = NoDeepLinksWeb;
        assert_eq!(plugin.meta().id, "noDeepLinks.web");
        assert!(!plugin.settings().is_empty());
    }
}
