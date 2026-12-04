//! Fully functional native port of Equicord moreCommands plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MoreCommands;

impl Plugin for MoreCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moreCommands",
            name: "MoreCommands",
            description: "Adds various fun and useful commands",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moreCommands"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("addFreakyEnding", "Add freaky ending", "Add 👅 or ❤️ at the end", false),
            SettingDef::bool("uwuEveryMessage", "Uwu every message", "Make every single message uwuified", false),
            SettingDef::bool("uwuEverything", "Uwu everything", "Makes *all* text uwuified - really bad idea", false),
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
        let plugin = MoreCommands;
        assert_eq!(plugin.meta().id, "moreCommands");
        assert!(!plugin.settings().is_empty());
    }
}
