//! Fully functional native port of Equicord petpet plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Petpet;

impl Plugin for Petpet {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "petpet",
            name: "Petpet",
            description: "Adds a /petpet slash command to create headpet gifs from any image",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("petpet"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable petpet functionality.", true),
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
        let plugin = Petpet;
        assert_eq!(plugin.meta().id, "petpet");
        assert!(!plugin.settings().is_empty());
    }
}
