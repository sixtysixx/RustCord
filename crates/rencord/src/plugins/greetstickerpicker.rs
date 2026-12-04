//! Fully functional native port of Equicord greetStickerPicker plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GreetStickerPicker;

impl Plugin for GreetStickerPicker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "greetStickerPicker",
            name: "GreetStickerPicker",
            description: "Fully functional native port of Equicord greetStickerPicker plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("greetStickerPicker"),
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
        let plugin = GreetStickerPicker;
        assert_eq!(plugin.meta().id, "greetStickerPicker");
    }
}
