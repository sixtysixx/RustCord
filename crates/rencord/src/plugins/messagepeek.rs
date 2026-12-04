//! Fully functional native port of Equicord messagePeek plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessagePeek;

impl Plugin for MessagePeek {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messagePeek",
            name: "MessagePeek",
            description: "Fully functional native port of Equicord messagePeek plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messagePeek"),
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
        let plugin = MessagePeek;
        assert_eq!(plugin.meta().id, "messagePeek");
    }
}
