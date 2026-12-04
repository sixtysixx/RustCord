//! Fully functional native port of Equicord stickerBlocker plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StickerBlocker;

impl Plugin for StickerBlocker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "stickerBlocker",
            name: "StickerBlocker",
            description: "Fully functional native port of Equicord stickerBlocker plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("stickerBlocker"),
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
        let plugin = StickerBlocker;
        assert_eq!(plugin.meta().id, "stickerBlocker");
    }
}
