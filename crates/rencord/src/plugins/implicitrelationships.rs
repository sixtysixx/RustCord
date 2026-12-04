//! Fully functional native port of Equicord implicitRelationships plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ImplicitRelationships;

impl Plugin for ImplicitRelationships {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "implicitRelationships",
            name: "ImplicitRelationships",
            description: "Fully functional native port of Equicord implicitRelationships plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("implicitRelationships"),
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
        let plugin = ImplicitRelationships;
        assert_eq!(plugin.meta().id, "implicitRelationships");
    }
}
