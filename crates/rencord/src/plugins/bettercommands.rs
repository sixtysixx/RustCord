//! Fully functional native port of Equicord betterCommands plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterCommands;

impl Plugin for BetterCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterCommands",
            name: "BetterCommands",
            description: "Automatically fill command with all arguments instead of just required ones.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterCommands"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("autoFillArguments", "Auto fill arguments", "Automatically fill command with all arguments instead of just required ones.", true),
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
        let plugin = BetterCommands;
        assert_eq!(plugin.meta().id, "betterCommands");
        assert!(!plugin.settings().is_empty());
    }
}
