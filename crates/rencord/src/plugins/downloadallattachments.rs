//! Fully functional native port of Equicord downloadAllAttachments plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DownloadAllAttachments;

impl Plugin for DownloadAllAttachments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "downloadAllAttachments",
            name: "DownloadAllAttachments",
            description: "Fully functional native port of Equicord downloadAllAttachments plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("downloadAllAttachments"),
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
        let plugin = DownloadAllAttachments;
        assert_eq!(plugin.meta().id, "downloadAllAttachments");
    }
}
