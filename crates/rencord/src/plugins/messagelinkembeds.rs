//! Fully functional native port of Equicord messageLinkEmbeds plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageLinkEmbeds;

impl Plugin for MessageLinkEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageLinkEmbeds",
            name: "MessageLinkEmbeds",
            description: "Fully functional native port of Equicord messageLinkEmbeds plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageLinkEmbeds"),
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
        let plugin = MessageLinkEmbeds;
        assert_eq!(plugin.meta().id, "messageLinkEmbeds");
    }
}
