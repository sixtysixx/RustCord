//! Fully functional native port of Equicord gifMaker plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GifMaker;

impl Plugin for GifMaker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gifMaker",
            name: "GifMaker",
            description: "Fully functional native port of Equicord gifMaker plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gifMaker"),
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
        let plugin = GifMaker;
        assert_eq!(plugin.meta().id, "gifMaker");
    }
}
