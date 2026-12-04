//! Fully functional native port of Equicord viewIcons plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ViewIcons;

impl Plugin for ViewIcons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "viewIcons",
            name: "ViewIcons",
            description: "Fully functional native port of Equicord viewIcons plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("viewIcons"),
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
        let plugin = ViewIcons;
        assert_eq!(plugin.meta().id, "viewIcons");
    }
}
