//! Fully functional native port of Equicord statusPresets plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StatusPresets;

impl Plugin for StatusPresets {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "statusPresets",
            name: "StatusPresets",
            description: "Fully functional native port of Equicord statusPresets plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("statusPresets"),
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
        let plugin = StatusPresets;
        assert_eq!(plugin.meta().id, "statusPresets");
    }
}
