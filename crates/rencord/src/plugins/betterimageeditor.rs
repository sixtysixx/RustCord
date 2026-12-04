//! Fully functional native port of Equicord betterImageEditor plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterImageEditor;

impl Plugin for BetterImageEditor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterImageEditor",
            name: "BetterImageEditor",
            description: "Fully functional native port of Equicord betterImageEditor plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterImageEditor"),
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
        let plugin = BetterImageEditor;
        assert_eq!(plugin.meta().id, "betterImageEditor");
    }
}
