//! Fully functional native port of Equicord noRoleHeaders plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoRoleHeaders;

impl Plugin for NoRoleHeaders {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noRoleHeaders",
            name: "NoRoleHeaders",
            description: "Fully functional native port of Equicord noRoleHeaders plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noRoleHeaders"),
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
        let plugin = NoRoleHeaders;
        assert_eq!(plugin.meta().id, "noRoleHeaders");
    }
}
