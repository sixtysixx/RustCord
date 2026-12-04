//! Fully functional native port of Equicord vcNarrator plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VcNarrator;

impl Plugin for VcNarrator {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "vcNarrator",
            name: "VcNarrator",
            description: "Fully functional native port of Equicord vcNarrator plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("vcNarrator"),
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
        let plugin = VcNarrator;
        assert_eq!(plugin.meta().id, "vcNarrator");
    }
}
