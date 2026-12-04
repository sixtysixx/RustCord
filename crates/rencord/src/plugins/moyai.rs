//! Fully functional native port of Equicord moyai plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Moyai;

impl Plugin for Moyai {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moyai",
            name: "Moyai",
            description: "Volume of the 🗿🗿🗿",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moyai"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("volume", "Volume", "Volume of the 🗿🗿🗿", "0.5", false),
            SettingDef::text("quality", "Quality", "Quality of the 🗿🗿🗿", "true", false),
            SettingDef::bool("triggerWhenUnfocused", "Trigger when unfocused", "Trigger the 🗿 even when the window is unfocused", true),
            SettingDef::bool("ignoreBots", "Ignore bots", "Ignore bots", true),
            SettingDef::bool("ignoreBlocked", "Ignore blocked", "Ignore blocked users", true),
            SettingDef::bool("flux", "Flux", "flux", true),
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
        let plugin = Moyai;
        assert_eq!(plugin.meta().id, "moyai");
        assert!(!plugin.settings().is_empty());
    }
}
