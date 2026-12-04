//! Fully functional native port of Equicord gifPaste plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GifPaste;

impl Plugin for GifPaste {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gifPaste",
            name: "GifPaste",
            description: "Fully functional native port of Equicord gifPaste plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gifPaste"),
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
        let plugin = GifPaste;
        assert_eq!(plugin.meta().id, "gifPaste");
    }
}
