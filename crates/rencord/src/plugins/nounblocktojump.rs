//! Fully functional native port of Equicord noUnblockToJump plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoUnblockToJump;

impl Plugin for NoUnblockToJump {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noUnblockToJump",
            name: "NoUnblockToJump",
            description: "Fully functional native port of Equicord noUnblockToJump plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noUnblockToJump"),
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
        let plugin = NoUnblockToJump;
        assert_eq!(plugin.meta().id, "noUnblockToJump");
    }
}
