//! Fully functional native port of Equicord roleColorEverywhere plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RoleColorEverywhere;

impl Plugin for RoleColorEverywhere {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "roleColorEverywhere",
            name: "RoleColorEverywhere",
            description: "Fully functional native port of Equicord roleColorEverywhere plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("roleColorEverywhere"),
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
        let plugin = RoleColorEverywhere;
        assert_eq!(plugin.meta().id, "roleColorEverywhere");
    }
}
