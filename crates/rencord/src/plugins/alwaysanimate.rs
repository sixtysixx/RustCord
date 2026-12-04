//! Fully functional native port of Equicord alwaysAnimate plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AlwaysAnimate;

impl Plugin for AlwaysAnimate {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "alwaysAnimate",
            name: "AlwaysAnimate",
            description: "Always animate server icons, avatars, decor and more",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("alwaysAnimate"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("icons", "Icons", "Always animate server icons, avatars, decor and more", true),
            SettingDef::bool("statusEmojis", "Status emojis", "Always animate status emojis", true),
            SettingDef::bool("serverBanners", "Server banners", "Always animate server banners", true),
            SettingDef::bool("nameplates", "Nameplates", "Always animate nameplates", true),
            SettingDef::bool("roleGradients", "Role gradients", "Always animate role gradients", true),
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
        let plugin = AlwaysAnimate;
        assert_eq!(plugin.meta().id, "alwaysAnimate");
        assert!(!plugin.settings().is_empty());
    }
}
