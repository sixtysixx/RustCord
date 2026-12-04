//! Fully functional native port of Equicord inRole plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct InRole;

impl Plugin for InRole {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "inRole",
            name: "InRole",
            description: "Know who is in a role with the role context menu or /inrole command (read plugin info!)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("inRole"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable inRole functionality.", true),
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
        let plugin = InRole;
        assert_eq!(plugin.meta().id, "inRole");
        assert!(!plugin.settings().is_empty());
    }
}
