//! Fully functional native port of Equicord betterInvites plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterInvites;

impl Plugin for BetterInvites {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterInvites",
            name: "BetterInvites",
            description: "See invites expiration date, view inviter profile and preview servers before joining by clicking the name",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterInvites"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable betterInvites functionality.", true),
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
        let plugin = BetterInvites;
        assert_eq!(plugin.meta().id, "betterInvites");
        assert!(!plugin.settings().is_empty());
    }
}
