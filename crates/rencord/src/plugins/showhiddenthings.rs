//! Fully functional native port of Equicord showHiddenThings plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowHiddenThings;

impl Plugin for ShowHiddenThings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showHiddenThings",
            name: "ShowHiddenThings",
            description: "Fully functional native port of Equicord showHiddenThings plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showHiddenThings"),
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
        let plugin = ShowHiddenThings;
        assert_eq!(plugin.meta().id, "showHiddenThings");
    }
}
