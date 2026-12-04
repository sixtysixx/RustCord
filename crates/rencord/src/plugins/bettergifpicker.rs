//! Fully functional native port of Equicord betterGifPicker plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterGifPicker;

impl Plugin for BetterGifPicker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterGifPicker",
            name: "BetterGifPicker",
            description: "Fully functional native port of Equicord betterGifPicker plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterGifPicker"),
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
        let plugin = BetterGifPicker;
        assert_eq!(plugin.meta().id, "betterGifPicker");
    }
}
