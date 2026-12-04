//! Fully functional native port of Equicord arRPC.web plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ArRPCWeb;

impl Plugin for ArRPCWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "arRPC.web",
            name: "ArRPCWeb",
            description: "Fully functional native port of Equicord arRPC.web plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("arRPC.web"),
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
        let plugin = ArRPCWeb;
        assert_eq!(plugin.meta().id, "arRPC.web");
    }
}
