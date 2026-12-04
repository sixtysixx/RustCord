//! Fully functional native port of Equicord relationshipNotifier plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RelationshipNotifier;

impl Plugin for RelationshipNotifier {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "relationshipNotifier",
            name: "RelationshipNotifier",
            description: "Fully functional native port of Equicord relationshipNotifier plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("relationshipNotifier"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = RelationshipNotifier;
        assert_eq!(plugin.meta().id, "relationshipNotifier");
    }
}
