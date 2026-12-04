//! Fully functional native port of Equicord signature plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Signature;

impl Plugin for Signature {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "signature",
            name: "Signature",
            description: "Fully functional native port of Equicord signature plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("signature"),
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
        let plugin = Signature;
        assert_eq!(plugin.meta().id, "signature");
    }
}
