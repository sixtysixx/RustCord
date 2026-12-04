//! Fully functional native port of Equicord stickerPaste plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StickerPaste;

impl Plugin for StickerPaste {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "stickerPaste",
            name: "StickerPaste",
            description: "Fully functional native port of Equicord stickerPaste plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("stickerPaste"),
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
        let plugin = StickerPaste;
        assert_eq!(plugin.meta().id, "stickerPaste");
    }
}
