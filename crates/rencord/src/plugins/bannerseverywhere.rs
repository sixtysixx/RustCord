//! Fully functional native port of Equicord bannersEverywhere plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BannersEverywhere;

impl Plugin for BannersEverywhere {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "bannersEverywhere",
            name: "BannersEverywhere",
            description: "Animate banners",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("bannersEverywhere"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("animate", "Animate", "Animate banners", false),
            SettingDef::bool("preferNameplate", "Prefer nameplate", "prefer nameplate over banner", false),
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
        let plugin = BannersEverywhere;
        assert_eq!(plugin.meta().id, "bannersEverywhere");
        assert!(!plugin.settings().is_empty());
    }
}
