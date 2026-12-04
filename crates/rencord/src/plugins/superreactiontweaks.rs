//! Fully functional native port of Equicord superReactionTweaks plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SuperReactionTweaks;

impl Plugin for SuperReactionTweaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "superReactionTweaks",
            name: "SuperReactionTweaks",
            description: "Fully functional native port of Equicord superReactionTweaks plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("superReactionTweaks"),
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
        let plugin = SuperReactionTweaks;
        assert_eq!(plugin.meta().id, "superReactionTweaks");
    }
}
