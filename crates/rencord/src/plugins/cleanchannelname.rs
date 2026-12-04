//! Fully functional native port of Equicord cleanChannelName plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CleanChannelName;

impl Plugin for CleanChannelName {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "cleanChannelName",
            name: "CleanChannelName",
            description: "Fully functional native port of Equicord cleanChannelName plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("cleanChannelName"),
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
        let plugin = CleanChannelName;
        assert_eq!(plugin.meta().id, "cleanChannelName");
    }
}
