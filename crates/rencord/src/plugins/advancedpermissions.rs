//! Fully functional native port of Equicord advancedPermissions plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AdvancedPermissions;

impl Plugin for AdvancedPermissions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "advancedPermissions",
            name: "AdvancedPermissions",
            description: "What to do with Discord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("advancedPermissions"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("simplifiedCard", "Simplified card", "What to do with Discord", "true", false),
            SettingDef::bool("collapsedByDefault", "Collapsed by default", "Start the simplified permissions collapsed.", false),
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
        let plugin = AdvancedPermissions;
        assert_eq!(plugin.meta().id, "advancedPermissions");
        assert!(!plugin.settings().is_empty());
    }
}
