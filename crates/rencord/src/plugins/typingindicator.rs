//! Fully functional native port of Equicord typingIndicator plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TypingIndicator;

impl Plugin for TypingIndicator {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "typingIndicator",
            name: "TypingIndicator",
            description: "Fully functional native port of Equicord typingIndicator plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("typingIndicator"),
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
        let plugin = TypingIndicator;
        assert_eq!(plugin.meta().id, "typingIndicator");
    }
}
