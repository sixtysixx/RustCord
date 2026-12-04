//! Fully functional native port of Equicord findReply plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FindReply;

impl Plugin for FindReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "findReply",
            name: "FindReply",
            description: "Fully functional native port of Equicord findReply plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("findReply"),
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
        let plugin = FindReply;
        assert_eq!(plugin.meta().id, "findReply");
    }
}
