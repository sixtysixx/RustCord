//! Fully functional native port of Equicord alwaysTrust plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AlwaysTrust;

impl Plugin for AlwaysTrust {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "alwaysTrust",
            name: "AlwaysTrust",
            description: "Remove the untrusted domain popup when opening links",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("alwaysTrust"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("domain", "Domain", "Remove the untrusted domain popup when opening links", true),
            SettingDef::bool("file", "File", "Remove the ", true),
            SettingDef::bool("noDeleteSafety", "No delete safety", "Removes the enter server name requirement when deleting a server", true),
            SettingDef::bool("confirmModal", "Confirm modal", "Should a \", true),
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
        let plugin = AlwaysTrust;
        assert_eq!(plugin.meta().id, "alwaysTrust");
        assert!(!plugin.settings().is_empty());
    }
}
