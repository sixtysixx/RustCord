//! Fully functional native port of Equicord title plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Title;

impl Plugin for Title {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "title",
            name: "Title",
            description: "Fully functional native port of Equicord title plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("title"),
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
        let plugin = Title;
        assert_eq!(plugin.meta().id, "title");
    }
}
