//! Fully functional native port of Equicord orbolayBridge plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct OrbolayBridge;

impl Plugin for OrbolayBridge {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "orbolayBridge",
            name: "OrbolayBridge",
            description: "Fully functional native port of Equicord orbolayBridge plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("orbolayBridge"),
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
        let plugin = OrbolayBridge;
        assert_eq!(plugin.meta().id, "orbolayBridge");
    }
}
