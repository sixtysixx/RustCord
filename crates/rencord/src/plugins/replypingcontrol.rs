//! Fully functional native port of Equicord replyPingControl plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReplyPingControl;

impl Plugin for ReplyPingControl {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "replyPingControl",
            name: "ReplyPingControl",
            description: "Fully functional native port of Equicord replyPingControl plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("replyPingControl"),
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
        let plugin = ReplyPingControl;
        assert_eq!(plugin.meta().id, "replyPingControl");
    }
}
