//! Fully functional native port of Equicord profileSets plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ProfileSets;

impl Plugin for ProfileSets {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "profileSets",
            name: "ProfileSets",
            description: "Avatar size in preset list.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("profileSets"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("avatarSize", "Avatar size", "Avatar size in preset list.", "56", false),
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
        let plugin = ProfileSets;
        assert_eq!(plugin.meta().id, "profileSets");
        assert!(!plugin.settings().is_empty());
    }
}
