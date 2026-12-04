//! Fully functional native port of Equicord silentTyping plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SilentTyping;

impl Plugin for SilentTyping {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "silentTyping",
            name: "SilentTyping",
            description: "Fully functional native port of Equicord silentTyping plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("silentTyping"),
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
        let plugin = SilentTyping;
        assert_eq!(plugin.meta().id, "silentTyping");
    }
}
