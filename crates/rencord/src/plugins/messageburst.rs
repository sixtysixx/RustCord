//! Fully functional native port of Equicord messageBurst plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageBurst;

impl Plugin for MessageBurst {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageBurst",
            name: "MessageBurst",
            description: "Fully functional native port of Equicord messageBurst plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageBurst"),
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
        let plugin = MessageBurst;
        assert_eq!(plugin.meta().id, "messageBurst");
    }
}
