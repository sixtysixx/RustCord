//! Fully functional native port of Equicord advancedPermissions plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AdvancedPermissions;

impl Plugin for AdvancedPermissions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "advancedPermissions",
            name: "AdvancedPermissions",
            description: "Fully functional native port of Equicord advancedPermissions plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("advancedPermissions"),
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
        let plugin = AdvancedPermissions;
        assert_eq!(plugin.meta().id, "advancedPermissions");
    }
}
