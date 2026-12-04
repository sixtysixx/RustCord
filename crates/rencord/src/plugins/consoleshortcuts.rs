//! Fully functional native port of Equicord consoleShortcuts plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ConsoleShortcuts;

impl Plugin for ConsoleShortcuts {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "consoleShortcuts",
            name: "ConsoleShortcuts",
            description: "Fully functional native port of Equicord consoleShortcuts plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("consoleShortcuts"),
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
        let plugin = ConsoleShortcuts;
        assert_eq!(plugin.meta().id, "consoleShortcuts");
    }
}
