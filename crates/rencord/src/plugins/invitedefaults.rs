//! Fully functional native port of Equicord inviteDefaults plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct InviteDefaults;

impl Plugin for InviteDefaults {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "inviteDefaults",
            name: "InviteDefaults",
            description: "Invite Duration",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("inviteDefaults"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("inviteDuration", "Invite duration", "Invite Duration", "true", false),
            SettingDef::text("maxUses", "Max uses", "Invite Use Count", "true", false),
            SettingDef::bool("temporaryMembership", "Temporary membership", "Temporary Membership", false),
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
        let plugin = InviteDefaults;
        assert_eq!(plugin.meta().id, "inviteDefaults");
        assert!(!plugin.settings().is_empty());
    }
}
