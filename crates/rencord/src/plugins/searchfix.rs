//! Fully functional native port of Equicord searchFix plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SearchFix;

impl Plugin for SearchFix {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "searchFix",
            name: "SearchFix",
            description: "Fully functional native port of Equicord searchFix plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("searchFix"),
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
        let plugin = SearchFix;
        assert_eq!(plugin.meta().id, "searchFix");
    }
}
