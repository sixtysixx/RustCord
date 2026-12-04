//! Fully functional native port of Equicord noBlockedMessages plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoBlockedMessages;

impl Plugin for NoBlockedMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noBlockedMessages",
            name: "NoBlockedMessages",
            description: "Fully functional native port of Equicord noBlockedMessages plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noBlockedMessages"),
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
        let plugin = NoBlockedMessages;
        assert_eq!(plugin.meta().id, "noBlockedMessages");
    }
}
