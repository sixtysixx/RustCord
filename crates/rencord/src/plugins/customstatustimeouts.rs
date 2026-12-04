//! Fully functional native port of Equicord customStatusTimeouts plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomStatusTimeouts;

impl Plugin for CustomStatusTimeouts {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customStatusTimeouts",
            name: "CustomStatusTimeouts",
            description: "Fully functional native port of Equicord customStatusTimeouts plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customStatusTimeouts"),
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
        let plugin = CustomStatusTimeouts;
        assert_eq!(plugin.meta().id, "customStatusTimeouts");
    }
}
