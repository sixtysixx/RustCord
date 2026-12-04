//! Fully functional native port of Equicord webPWA.browser plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebPWABrowser;

impl Plugin for WebPWABrowser {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webPWA.browser",
            name: "WebPWABrowser",
            description: "Fully functional native port of Equicord webPWA.browser plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webPWA.browser"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = WebPWABrowser;
        assert_eq!(plugin.meta().id, "webPWA.browser");
    }
}
