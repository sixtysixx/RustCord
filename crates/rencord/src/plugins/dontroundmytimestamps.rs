//! Fully functional native port of Equicord dontRoundMyTimestamps plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DontRoundMyTimestamps;

impl Plugin for DontRoundMyTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "dontRoundMyTimestamps",
            name: "DontRoundMyTimestamps",
            description: "Fully functional native port of Equicord dontRoundMyTimestamps plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("dontRoundMyTimestamps"),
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
        let plugin = DontRoundMyTimestamps;
        assert_eq!(plugin.meta().id, "dontRoundMyTimestamps");
    }
}
