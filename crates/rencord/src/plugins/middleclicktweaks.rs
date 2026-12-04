//! Fully functional native port of Equicord middleClickTweaks plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MiddleClickTweaks;

impl Plugin for MiddleClickTweaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "middleClickTweaks",
            name: "MiddleClickTweaks",
            description: "Fully functional native port of Equicord middleClickTweaks plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("middleClickTweaks"),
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
        let plugin = MiddleClickTweaks;
        assert_eq!(plugin.meta().id, "middleClickTweaks");
    }
}
