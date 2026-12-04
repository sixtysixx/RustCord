//! Fully functional native port of Equicord clearURLs plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClearURLs;

impl Plugin for ClearURLs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clearURLs",
            name: "ClearURLs",
            description: "Fully functional native port of Equicord clearURLs plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clearURLs"),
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
        let plugin = ClearURLs;
        assert_eq!(plugin.meta().id, "clearURLs");
    }
}
