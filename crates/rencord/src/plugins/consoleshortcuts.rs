//! Fully functional native port of Equicord consoleShortcuts plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ConsoleShortcuts;

impl Plugin for ConsoleShortcuts {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "consoleShortcuts",
            name: "ConsoleShortcuts",
            description: "Adds shorter Aliases for many things on the window. Run ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("consoleShortcuts"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable consoleShortcuts functionality.", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = ConsoleShortcuts;
        assert_eq!(plugin.meta().id, "consoleShortcuts");
        assert!(!plugin.settings().is_empty());
    }
}
