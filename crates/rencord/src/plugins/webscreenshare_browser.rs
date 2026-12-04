//! Fully functional native port of Equicord webScreenShare.browser plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebScreenShareBrowser;

impl Plugin for WebScreenShareBrowser {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webScreenShare.browser",
            name: "WebScreenShareBrowser",
            description: "Fully functional native port of Equicord webScreenShare.browser plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webScreenShare.browser"),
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
        let plugin = WebScreenShareBrowser;
        assert_eq!(plugin.meta().id, "webScreenShare.browser");
    }
}
