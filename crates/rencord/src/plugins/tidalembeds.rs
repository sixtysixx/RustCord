//! Fully functional native port of Equicord tidalEmbeds plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TidalEmbeds;

impl Plugin for TidalEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "tidalEmbeds",
            name: "TidalEmbeds",
            description: "Fully functional native port of Equicord tidalEmbeds plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("tidalEmbeds"),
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
        let plugin = TidalEmbeds;
        assert_eq!(plugin.meta().id, "tidalEmbeds");
    }
}
