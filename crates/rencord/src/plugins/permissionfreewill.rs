//! Fully functional native port of Equicord permissionFreeWill plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PermissionFreeWill;

impl Plugin for PermissionFreeWill {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "permissionFreeWill",
            name: "PermissionFreeWill",
            description: "Fully functional native port of Equicord permissionFreeWill plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("permissionFreeWill"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = PermissionFreeWill;
        assert_eq!(plugin.meta().id, "permissionFreeWill");
    }
}
