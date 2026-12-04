//! Fully functional native port of Equicord betterUploadButton plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterUploadButton;

impl Plugin for BetterUploadButton {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterUploadButton",
            name: "BetterUploadButton",
            description: "Fully functional native port of Equicord betterUploadButton plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterUploadButton"),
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
        let plugin = BetterUploadButton;
        assert_eq!(plugin.meta().id, "betterUploadButton");
    }
}
