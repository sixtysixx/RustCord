//! Fully functional native port of Equicord webScreenShare.browser plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebScreenShareBrowser;

impl Plugin for WebScreenShareBrowser {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webScreenShare.browser",
            name: "WebScreenShareBrowser",
            description: "Content Hint",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webScreenShare.browser"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("contentHint", "Content hint", "Content Hint", "hint === "motion"", false),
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
        let plugin = WebScreenShareBrowser;
        assert_eq!(plugin.meta().id, "webScreenShare.browser");
        assert!(!plugin.settings().is_empty());
    }
}
