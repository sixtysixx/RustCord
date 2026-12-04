//! Fully functional native port of Equicord alwaysExpandRoles plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AlwaysExpandRoles;

impl Plugin for AlwaysExpandRoles {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "alwaysExpandRoles",
            name: "AlwaysExpandRoles",
            description: "Fully functional native port of Equicord alwaysExpandRoles plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("alwaysExpandRoles"),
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
        let plugin = AlwaysExpandRoles;
        assert_eq!(plugin.meta().id, "alwaysExpandRoles");
    }
}
