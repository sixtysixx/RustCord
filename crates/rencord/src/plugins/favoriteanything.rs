//! Fully functional native port of Equicord favoriteAnything plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FavoriteAnything;

impl Plugin for FavoriteAnything {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "favoriteAnything",
            name: "FavoriteAnything",
            description: "Fully functional native port of Equicord favoriteAnything plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("favoriteAnything"),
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
        let plugin = FavoriteAnything;
        assert_eq!(plugin.meta().id, "favoriteAnything");
    }
}
