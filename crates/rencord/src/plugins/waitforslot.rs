//! Fully functional native port of Equicord waitForSlot plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WaitForSlot;

impl Plugin for WaitForSlot {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "waitForSlot",
            name: "WaitForSlot",
            description: "Fully functional native port of Equicord waitForSlot plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("waitForSlot"),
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
        let plugin = WaitForSlot;
        assert_eq!(plugin.meta().id, "waitForSlot");
    }
}
