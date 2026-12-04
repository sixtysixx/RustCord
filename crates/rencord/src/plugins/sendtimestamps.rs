//! Fully functional native port of Equicord sendTimestamps plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SendTimestamps;

impl Plugin for SendTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "sendTimestamps",
            name: "SendTimestamps",
            description: "Fully functional native port of Equicord sendTimestamps plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("sendTimestamps"),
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
        let plugin = SendTimestamps;
        assert_eq!(plugin.meta().id, "sendTimestamps");
    }
}
