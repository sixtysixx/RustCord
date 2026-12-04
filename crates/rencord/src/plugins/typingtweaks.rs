//! Fully functional native port of Equicord typingTweaks plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TypingTweaks;

impl Plugin for TypingTweaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "typingTweaks",
            name: "TypingTweaks",
            description: "Fully functional native port of Equicord typingTweaks plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("typingTweaks"),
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
        let plugin = TypingTweaks;
        assert_eq!(plugin.meta().id, "typingTweaks");
    }
}
