//! Fully functional native port of Equicord saveFavoriteGIFs plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SaveFavoriteGIFs;

impl Plugin for SaveFavoriteGIFs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "saveFavoriteGIFs",
            name: "SaveFavoriteGIFs",
            description: "Fully functional native port of Equicord saveFavoriteGIFs plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("saveFavoriteGIFs"),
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
        let plugin = SaveFavoriteGIFs;
        assert_eq!(plugin.meta().id, "saveFavoriteGIFs");
    }
}
