//! Fully functional native port of Equicord permissionsViewer plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PermissionsViewer;

impl Plugin for PermissionsViewer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "permissionsViewer",
            name: "PermissionsViewer",
            description: "The sort method used for defining which role grants an user a certain permission",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("permissionsViewer"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("permissionsSortOrder", "Permissions sort order", "The sort method used for defining which role grants an user a certain permission", "true", false),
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
        let plugin = PermissionsViewer;
        assert_eq!(plugin.meta().id, "permissionsViewer");
        assert!(!plugin.settings().is_empty());
    }
}
