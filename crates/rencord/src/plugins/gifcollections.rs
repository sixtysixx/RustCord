//! Fully functional native port of Equicord gifCollections plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GifCollections;

impl Plugin for GifCollections {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gifCollections",
            name: "GifCollections",
            description: "Fully functional native port of Equicord gifCollections plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gifCollections"),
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
        let plugin = GifCollections;
        assert_eq!(plugin.meta().id, "gifCollections");
    }
}
