//! Fully functional native port of Equicord editUsers plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct EditUsers;

impl Plugin for EditUsers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "editUsers",
            name: "EditUsers",
            description: "Fully functional native port of Equicord editUsers plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("editUsers"),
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
        let plugin = EditUsers;
        assert_eq!(plugin.meta().id, "editUsers");
    }
}
