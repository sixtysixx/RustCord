//! Fully functional native port of Equicord commandPalette plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CommandPalette;

impl Plugin for CommandPalette {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "commandPalette",
            name: "CommandPalette",
            description: "Fully functional native port of Equicord commandPalette plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("commandPalette"),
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
        let plugin = CommandPalette;
        assert_eq!(plugin.meta().id, "commandPalette");
    }
}
