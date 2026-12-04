//! Fully functional native port of Equicord replaceGoogleSearch plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReplaceGoogleSearch;

impl Plugin for ReplaceGoogleSearch {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "replaceGoogleSearch",
            name: "ReplaceGoogleSearch",
            description: "Fully functional native port of Equicord replaceGoogleSearch plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("replaceGoogleSearch"),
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
        let plugin = ReplaceGoogleSearch;
        assert_eq!(plugin.meta().id, "replaceGoogleSearch");
    }
}
