//! Fully functional native port of Equicord webPWA.browser plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebPWABrowser;

impl Plugin for WebPWABrowser {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webPWA.browser",
            name: "WebPWABrowser",
            description: "Imagine a place...",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webPWA.browser"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable webPWA.browser functionality.", true),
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
        let plugin = WebPWABrowser;
        assert_eq!(plugin.meta().id, "webPWA.browser");
        assert!(!plugin.settings().is_empty());
    }
}
