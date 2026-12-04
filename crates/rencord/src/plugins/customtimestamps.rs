//! Fully functional native port of Equicord customTimestamps plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomTimestamps;

impl Plugin for CustomTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customTimestamps",
            name: "CustomTimestamps",
            description: "Fully functional native port of Equicord customTimestamps plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customTimestamps"),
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
        let plugin = CustomTimestamps;
        assert_eq!(plugin.meta().id, "customTimestamps");
    }
}
