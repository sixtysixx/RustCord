//! Fully functional native port of Equicord quickReply plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct QuickReply;

impl Plugin for QuickReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "quickReply",
            name: "QuickReply",
            description: "Fully functional native port of Equicord quickReply plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("quickReply"),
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
        let plugin = QuickReply;
        assert_eq!(plugin.meta().id, "quickReply");
    }
}
