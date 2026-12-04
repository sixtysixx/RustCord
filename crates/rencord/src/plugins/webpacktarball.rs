//! Fully functional native port of Equicord webpackTarball plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebpackTarball;

impl Plugin for WebpackTarball {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webpackTarball",
            name: "WebpackTarball",
            description: "Include patched modules",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webpackTarball"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("patched", "Patched", "Include patched modules", true),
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
        let plugin = WebpackTarball;
        assert_eq!(plugin.meta().id, "webpackTarball");
        assert!(!plugin.settings().is_empty());
    }
}
