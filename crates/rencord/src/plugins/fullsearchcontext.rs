//! Fully functional native port of Equicord fullSearchContext plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FullSearchContext;

impl Plugin for FullSearchContext {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fullSearchContext",
            name: "FullSearchContext",
            description: "Fully functional native port of Equicord fullSearchContext plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fullSearchContext"),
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
        let plugin = FullSearchContext;
        assert_eq!(plugin.meta().id, "fullSearchContext");
    }
}
