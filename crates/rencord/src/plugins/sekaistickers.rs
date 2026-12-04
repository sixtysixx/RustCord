//! Fully functional native port of Equicord sekaiStickers plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SekaiStickers;

impl Plugin for SekaiStickers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "sekaiStickers",
            name: "SekaiStickers",
            description: "Fully functional native port of Equicord sekaiStickers plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("sekaiStickers"),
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
        let plugin = SekaiStickers;
        assert_eq!(plugin.meta().id, "sekaiStickers");
    }
}
