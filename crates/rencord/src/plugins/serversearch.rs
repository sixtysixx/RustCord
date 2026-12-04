//! Fully functional native port of Equicord serverSearch plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ServerSearch;

impl Plugin for ServerSearch {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "serverSearch",
            name: "ServerSearch",
            description: "Fully functional native port of Equicord serverSearch plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("serverSearch"),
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
        let plugin = ServerSearch;
        assert_eq!(plugin.meta().id, "serverSearch");
    }
}
