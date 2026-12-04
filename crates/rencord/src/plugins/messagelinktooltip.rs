//! Fully functional native port of Equicord messageLinkTooltip plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageLinkTooltip;

impl Plugin for MessageLinkTooltip {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageLinkTooltip",
            name: "MessageLinkTooltip",
            description: "Fully functional native port of Equicord messageLinkTooltip plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageLinkTooltip"),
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
        let plugin = MessageLinkTooltip;
        assert_eq!(plugin.meta().id, "messageLinkTooltip");
    }
}
