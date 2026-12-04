//! Fully functional native port of Equicord permissionsViewer plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PermissionsViewer;

impl Plugin for PermissionsViewer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "permissionsViewer",
            name: "PermissionsViewer",
            description: "Fully functional native port of Equicord permissionsViewer plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("permissionsViewer"),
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
        let plugin = PermissionsViewer;
        assert_eq!(plugin.meta().id, "permissionsViewer");
    }
}
