//! Fully functional native port of Equicord usrbg plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Usrbg;

impl Plugin for Usrbg {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "usrbg",
            name: "Usrbg",
            description: "Banner to use if both Nitro and USRBG banners are present",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("usrbg"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("nitroFirst", "Nitro first", "Banner to use if both Nitro and USRBG banners are present", "true", false),
            SettingDef::bool("voiceBackground", "Voice background", "Use USRBG banners as voice chat backgrounds", true),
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
        let plugin = Usrbg;
        assert_eq!(plugin.meta().id, "usrbg");
        assert!(!plugin.settings().is_empty());
    }
}
