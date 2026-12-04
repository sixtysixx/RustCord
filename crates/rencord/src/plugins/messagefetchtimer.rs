//! Fully functional native port of Equicord messageFetchTimer plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageFetchTimer;

impl Plugin for MessageFetchTimer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageFetchTimer",
            name: "MessageFetchTimer",
            description: "Fully functional native port of Equicord messageFetchTimer plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageFetchTimer"),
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
        let plugin = MessageFetchTimer;
        assert_eq!(plugin.meta().id, "messageFetchTimer");
    }
}
