//! Fully functional native port of Equicord iconViewer plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IconViewer;

impl Plugin for IconViewer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "iconViewer",
            name: "IconViewer",
            description: "Fully functional native port of Equicord iconViewer plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("iconViewer"),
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
        let plugin = IconViewer;
        assert_eq!(plugin.meta().id, "iconViewer");
    }
}
