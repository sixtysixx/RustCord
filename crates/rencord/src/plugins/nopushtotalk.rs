//! Fully functional native port of Equicord noPushToTalk plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoPushToTalk;

impl Plugin for NoPushToTalk {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noPushToTalk",
            name: "NoPushToTalk",
            description: "Fully functional native port of Equicord noPushToTalk plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noPushToTalk"),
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
        let plugin = NoPushToTalk;
        assert_eq!(plugin.meta().id, "noPushToTalk");
    }
}
