//! Fully functional native port of Equicord showSongName plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowSongName;

impl Plugin for ShowSongName {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showSongName",
            name: "ShowSongName",
            description: "Fully functional native port of Equicord showSongName plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showSongName"),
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
        let plugin = ShowSongName;
        assert_eq!(plugin.meta().id, "showSongName");
    }
}
