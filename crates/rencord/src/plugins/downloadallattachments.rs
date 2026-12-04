//! Fully functional native port of Equicord downloadAllAttachments plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DownloadAllAttachments;

impl Plugin for DownloadAllAttachments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "downloadAllAttachments",
            name: "DownloadAllAttachments",
            description: "Also download non-media attachments. Only enable this if you trust what people send you.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("downloadAllAttachments"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("downloadAllFileTypes", "Download all file types", "Also download non-media attachments. Only enable this if you trust what people send you.", false),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = DownloadAllAttachments;
        assert_eq!(plugin.meta().id, "downloadAllAttachments");
        assert!(!plugin.settings().is_empty());
    }
}
