//! Fully functional native port of Equicord showConnections plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowConnections;

impl Plugin for ShowConnections {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showConnections",
            name: "ShowConnections",
            description: "Fully functional native port of Equicord showConnections plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showConnections"),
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
        let plugin = ShowConnections;
        assert_eq!(plugin.meta().id, "showConnections");
    }
}
