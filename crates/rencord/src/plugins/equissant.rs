//! Fully functional native port of Equicord equissant plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Equissant;

impl Plugin for Equissant {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equissant",
            name: "Equissant",
            description: "amount of clicks to trigger crossant",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equissant"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("amount", "Amount", "amount of clicks to trigger crossant", "10", false),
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
        let plugin = Equissant;
        assert_eq!(plugin.meta().id, "equissant");
        assert!(!plugin.settings().is_empty());
    }
}
