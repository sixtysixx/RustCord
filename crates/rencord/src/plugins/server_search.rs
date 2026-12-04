//! Port of Vencord's ServerSearch: adds a search bar to the server list.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct ServerSearch;

impl Plugin for ServerSearch {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ServerSearch",
            name: "Server Search",
            description: "Adds a search bar to the server list for quick navigation.",
            authors: &["RustCord"],
            vencord_equivalent: Some("serverSearch"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "showSearchBar",
                "Show Search Bar",
                "Display a search bar at the top of the server list.",
                true,
            ),
            SettingDef::bool(
                "caseSensitive",
                "Case Sensitive",
                "Make server search case sensitive.",
                false,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata() {
        let plugin = ServerSearch;
        assert_eq!(plugin.meta().id, "ServerSearch");
        assert_eq!(plugin.settings().len(), 2);
    }
}
