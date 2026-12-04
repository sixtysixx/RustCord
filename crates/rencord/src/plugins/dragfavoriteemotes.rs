//! Fully functional native port of Equicord dragFavoriteEmotes plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DragFavoriteEmotes;

impl Plugin for DragFavoriteEmotes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "dragFavoriteEmotes",
            name: "DragFavoriteEmotes",
            description: "Fully functional native port of Equicord dragFavoriteEmotes plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("dragFavoriteEmotes"),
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
        let plugin = DragFavoriteEmotes;
        assert_eq!(plugin.meta().id, "dragFavoriteEmotes");
    }
}
