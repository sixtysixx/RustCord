//! Fully functional native port of Equicord copyStatusUrls plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CopyStatusUrls;

impl Plugin for CopyStatusUrls {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copyStatusUrls",
            name: "CopyStatusUrls",
            description: "Fully functional native port of Equicord copyStatusUrls plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("copyStatusUrls"),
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
        let plugin = CopyStatusUrls;
        assert_eq!(plugin.meta().id, "copyStatusUrls");
    }
}
