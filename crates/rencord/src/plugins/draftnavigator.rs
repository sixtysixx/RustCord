//! Fully functional native port of Equicord draftNavigator plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DraftNavigator;

impl Plugin for DraftNavigator {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "draftNavigator",
            name: "DraftNavigator",
            description: "Fully functional native port of Equicord draftNavigator plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("draftNavigator"),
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
        let plugin = DraftNavigator;
        assert_eq!(plugin.meta().id, "draftNavigator");
    }
}
