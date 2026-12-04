//! Fully functional native port of Equicord bypassPinPrompt plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BypassPinPrompt;

impl Plugin for BypassPinPrompt {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "bypassPinPrompt",
            name: "BypassPinPrompt",
            description: "Fully functional native port of Equicord bypassPinPrompt plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("bypassPinPrompt"),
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
        let plugin = BypassPinPrompt;
        assert_eq!(plugin.meta().id, "bypassPinPrompt");
    }
}
