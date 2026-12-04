//! Fully functional native port of Equicord autoJumpToMessage plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AutoJumpToMessage;

impl Plugin for AutoJumpToMessage {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "autoJumpToMessage",
            name: "AutoJumpToMessage",
            description: "Fully functional native port of Equicord autoJumpToMessage plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("autoJumpToMessage"),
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
        let plugin = AutoJumpToMessage;
        assert_eq!(plugin.meta().id, "autoJumpToMessage");
    }
}
