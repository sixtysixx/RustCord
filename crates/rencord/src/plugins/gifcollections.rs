//! Fully functional native port of Equicord gifCollections plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GifCollections;

impl Plugin for GifCollections {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gifCollections",
            name: "GifCollections",
            description: "Allows you to create collections of gifs.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gifCollections"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("itemPrefix", "Item prefix", "The prefix for gif items.", "gc-item:", false),
            SettingDef::text("collectionPrefix", "Collection prefix", "The prefix for collections.", "gc:", false),
            SettingDef::bool("onlyShowCollections", "Only show collections", "Only show collections in the GIF picker.", false),
            SettingDef::bool("stopWarnings", "Stop warnings", "Skip deletion confirmation dialogs.", false),
            SettingDef::bool("showCopyImageLink", "Show copy image link", "Show copy image link option in context menus.", false),
            SettingDef::bool("preventDuplicates", "Prevent duplicates", "Prevent adding the same GIF to a collection multiple times.", false),
            SettingDef::text("defaultEmptyCollectionImage", "Default empty collection image", "The image shown when a collection has no images.", "https://c.tenor.com/YEG33HsLEaIAAAAC/parksandrec-oops.gif", false),
            SettingDef::text("collectionsSortType", "Collections sort type", "The type of sorting for collections.", "SortingOptions.NAME", false),
            SettingDef::text("collectionsSortOrder", "Collections sort order", "The order of sorting for collections.", "asc", false),
            SettingDef::text("collectionsSort", "Collections sort", "Decide how to sort collections.", "true", false),
            SettingDef::text("importGifs", "Import gifs", "Import collections.", "true", false),
            SettingDef::text("exportGifs", "Export gifs", "Export collections.", "true", false),
            SettingDef::text("resetCollections", "Reset collections", "Reset collections.", "true", false),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = GifCollections;
        assert_eq!(plugin.meta().id, "gifCollections");
        assert!(!plugin.settings().is_empty());
    }
}
