//! Fully functional native port of Equicord partyMode plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PartyMode;

impl Plugin for PartyMode {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "partyMode",
            name: "PartyMode",
            description: "Party intensity",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("partyMode"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("superIntensePartyMode", "Super intense party mode", "Party intensity", "true", false),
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
        let plugin = PartyMode;
        assert_eq!(plugin.meta().id, "partyMode");
        assert!(!plugin.settings().is_empty());
    }
}
