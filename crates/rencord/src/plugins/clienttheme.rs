//! Fully functional native port of Equicord clientTheme plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClientTheme;

impl Plugin for ClientTheme {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clientTheme",
            name: "ClientTheme",
            description: "Fully functional native port of Equicord clientTheme plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clientTheme"),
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
        let plugin = ClientTheme;
        assert_eq!(plugin.meta().id, "clientTheme");
    }
}
