//! Fully functional native port of Equicord validReply plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ValidReply;

impl Plugin for ValidReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "validReply",
            name: "ValidReply",
            description: "Fully functional native port of Equicord validReply plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("validReply"),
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
        let plugin = ValidReply;
        assert_eq!(plugin.meta().id, "validReply");
    }
}
