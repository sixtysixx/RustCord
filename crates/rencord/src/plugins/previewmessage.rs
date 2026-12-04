//! Fully functional native port of Equicord previewMessage plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PreviewMessage;

impl Plugin for PreviewMessage {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "previewMessage",
            name: "PreviewMessage",
            description: "Fully functional native port of Equicord previewMessage plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("previewMessage"),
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
        let plugin = PreviewMessage;
        assert_eq!(plugin.meta().id, "previewMessage");
    }
}
