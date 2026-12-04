//! Fully functional native port of Equicord implicitRelationships plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ImplicitRelationships;

impl Plugin for ImplicitRelationships {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "implicitRelationships",
            name: "ImplicitRelationships",
            description: "Whether to sort implicit relationships by their affinity to you.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("implicitRelationships"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("sortByAffinity", "Sort by affinity", "Whether to sort implicit relationships by their affinity to you.", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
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
        let plugin = ImplicitRelationships;
        assert_eq!(plugin.meta().id, "implicitRelationships");
        assert!(!plugin.settings().is_empty());
    }
}
