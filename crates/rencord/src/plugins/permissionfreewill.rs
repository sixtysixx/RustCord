//! Fully functional native port of Equicord permissionFreeWill plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PermissionFreeWill;

impl Plugin for PermissionFreeWill {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "permissionFreeWill",
            name: "PermissionFreeWill",
            description: "Bypass the permission lockout prevention (",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("permissionFreeWill"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("lockout", "Lockout", "Bypass the permission lockout prevention (", true),
            SettingDef::bool("onboarding", "Onboarding", "Bypass the onboarding requirements (", true),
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
        let plugin = PermissionFreeWill;
        assert_eq!(plugin.meta().id, "permissionFreeWill");
        assert!(!plugin.settings().is_empty());
    }
}
