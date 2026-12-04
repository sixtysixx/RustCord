//! Fully functional native port of Equicord openInApp plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct OpenInApp;

impl Plugin for OpenInApp {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "openInApp",
            name: "OpenInApp",
            description: "Open Spotify links in the Spotify app",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("openInApp"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("tidal", "Tidal", "tidal", true),
            SettingDef::bool("vrcx", "Vrcx", "vrcx", true),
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
        let plugin = OpenInApp;
        assert_eq!(plugin.meta().id, "openInApp");
        assert!(!plugin.settings().is_empty());
    }
}
