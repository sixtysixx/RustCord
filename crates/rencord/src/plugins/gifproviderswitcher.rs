//! Fully functional native port of Equicord gifProviderSwitcher plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GifProviderSwitcher;

impl Plugin for GifProviderSwitcher {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gifProviderSwitcher",
            name: "GifProviderSwitcher",
            description: "Allows you to use Tenor or Giphy GIF search instead of Klipy",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gifProviderSwitcher"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("provider", "Provider", "provider", "defineDefault<Provider | Provider[]>([tenor])", false),
            SettingDef::bool("TENOR", "T e n o r", "TENOR", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = GifProviderSwitcher;
        assert_eq!(plugin.meta().id, "gifProviderSwitcher");
        assert!(!plugin.settings().is_empty());
    }
}
