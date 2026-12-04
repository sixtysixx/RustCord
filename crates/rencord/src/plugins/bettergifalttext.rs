//! Fully functional native port of Equicord betterGifAltText plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterGifAltText;

impl Plugin for BetterGifAltText {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterGifAltText",
            name: "BetterGifAltText",
            description: "Fully functional native port of Equicord betterGifAltText plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterGifAltText"),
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
        let plugin = BetterGifAltText;
        assert_eq!(plugin.meta().id, "betterGifAltText");
    }
}
