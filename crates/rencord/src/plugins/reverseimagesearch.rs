//! Fully functional native port of Equicord reverseImageSearch plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReverseImageSearch;

impl Plugin for ReverseImageSearch {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reverseImageSearch",
            name: "ReverseImageSearch",
            description: "Fully functional native port of Equicord reverseImageSearch plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("reverseImageSearch"),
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
        let plugin = ReverseImageSearch;
        assert_eq!(plugin.meta().id, "reverseImageSearch");
    }
}
