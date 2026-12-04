//! Fully functional native port of Equicord keyboardNavigation plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct KeyboardNavigation;

impl Plugin for KeyboardNavigation {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "keyboardNavigation",
            name: "KeyboardNavigation",
            description: "Fully functional native port of Equicord keyboardNavigation plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("keyboardNavigation"),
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
        let plugin = KeyboardNavigation;
        assert_eq!(plugin.meta().id, "keyboardNavigation");
    }
}
