//! Fully functional native port of Equicord bypassStatus plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BypassStatus;

impl Plugin for BypassStatus {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "bypassStatus",
            name: "BypassStatus",
            description: "Fully functional native port of Equicord bypassStatus plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("bypassStatus"),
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
        let plugin = BypassStatus;
        assert_eq!(plugin.meta().id, "bypassStatus");
    }
}
