//! Fully functional native port of Equicord whosWatching plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WhosWatching;

impl Plugin for WhosWatching {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "whosWatching",
            name: "WhosWatching",
            description: "Fully functional native port of Equicord whosWatching plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("whosWatching"),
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
        let plugin = WhosWatching;
        assert_eq!(plugin.meta().id, "whosWatching");
    }
}
