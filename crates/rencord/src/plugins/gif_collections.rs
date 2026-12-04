//! Port of Vencord's GifCollections: quick access to saved GIF collections.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct GifCollections;

impl GifCollections {
    pub fn format_collection_name(name: &str) -> String {
        name.trim().to_string()
    }
}

impl Plugin for GifCollections {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "GifCollections",
            name: "GIF Collections",
            description: "Adds quick access to saved GIF collections in the GIF picker.",
            authors: &["RustCord"],
            vencord_equivalent: Some("gifCollections"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable GIF collections.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_collection_name() {
        assert_eq!(GifCollections::format_collection_name("  favs  "), "favs");
    }
}
