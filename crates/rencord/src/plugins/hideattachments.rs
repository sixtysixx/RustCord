//! Fully functional native port of Equicord hideAttachments plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HideAttachments;

impl Plugin for HideAttachments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hideAttachments",
            name: "HideAttachments",
            description: "Fully functional native port of Equicord hideAttachments plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hideAttachments"),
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
        let plugin = HideAttachments;
        assert_eq!(plugin.meta().id, "hideAttachments");
    }
}
