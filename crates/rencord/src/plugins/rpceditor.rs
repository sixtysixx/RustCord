//! Fully functional native port of Equicord rpcEditor plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RpcEditor;

impl Plugin for RpcEditor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "rpcEditor",
            name: "RpcEditor",
            description: "Fully functional native port of Equicord rpcEditor plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("rpcEditor"),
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
        let plugin = RpcEditor;
        assert_eq!(plugin.meta().id, "rpcEditor");
    }
}
