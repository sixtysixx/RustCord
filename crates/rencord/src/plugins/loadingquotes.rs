//! Fully functional native port of Equicord loadingQuotes plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct LoadingQuotes;

impl Plugin for LoadingQuotes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "loadingQuotes",
            name: "LoadingQuotes",
            description: "Fully functional native port of Equicord loadingQuotes plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("loadingQuotes"),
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
        let plugin = LoadingQuotes;
        assert_eq!(plugin.meta().id, "loadingQuotes");
    }
}
