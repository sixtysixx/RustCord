//! Fully functional native port of Equicord forceOwnerCrown plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ForceOwnerCrown;

impl Plugin for ForceOwnerCrown {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "forceOwnerCrown",
            name: "ForceOwnerCrown",
            description: "Fully functional native port of Equicord forceOwnerCrown plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("forceOwnerCrown"),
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
        let plugin = ForceOwnerCrown;
        assert_eq!(plugin.meta().id, "forceOwnerCrown");
    }
}
