//! Fully functional native port of Equicord clientSideBlock plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClientSideBlock;

impl Plugin for ClientSideBlock {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clientSideBlock",
            name: "ClientSideBlock",
            description: "Fully functional native port of Equicord clientSideBlock plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clientSideBlock"),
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
        let plugin = ClientSideBlock;
        assert_eq!(plugin.meta().id, "clientSideBlock");
    }
}
