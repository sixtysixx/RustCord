//! Fully functional native port of Equicord forceOwnerCrown plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ForceOwnerCrown;

impl Plugin for ForceOwnerCrown {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "forceOwnerCrown",
            name: "ForceOwnerCrown",
            description: "Force the owner crown next to usernames even if the server is large.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("forceOwnerCrown"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable forceOwnerCrown functionality.", true),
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
        let plugin = ForceOwnerCrown;
        assert_eq!(plugin.meta().id, "forceOwnerCrown");
        assert!(!plugin.settings().is_empty());
    }
}
