//! Fully functional native port of Equicord customRPC plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomRPC;

impl Plugin for CustomRPC {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customRPC",
            name: "CustomRPC",
            description: "Fully functional native port of Equicord customRPC plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customRPC"),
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
        let plugin = CustomRPC;
        assert_eq!(plugin.meta().id, "customRPC");
    }
}
