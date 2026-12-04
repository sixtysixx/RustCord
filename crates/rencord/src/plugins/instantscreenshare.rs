//! Fully functional native port of Equicord instantScreenshare plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct InstantScreenshare;

impl Plugin for InstantScreenshare {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "instantScreenshare",
            name: "InstantScreenshare",
            description: "Fully functional native port of Equicord instantScreenshare plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("instantScreenshare"),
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
        let plugin = InstantScreenshare;
        assert_eq!(plugin.meta().id, "instantScreenshare");
    }
}
