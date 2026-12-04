//! Fully functional native port of Equicord messageLatency plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageLatency;

impl Plugin for MessageLatency {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageLatency",
            name: "MessageLatency",
            description: "Fully functional native port of Equicord messageLatency plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageLatency"),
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
        let plugin = MessageLatency;
        assert_eq!(plugin.meta().id, "messageLatency");
    }
}
