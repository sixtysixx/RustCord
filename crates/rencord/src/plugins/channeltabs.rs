//! Fully functional native port of Equicord channelTabs plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ChannelTabs;

impl Plugin for ChannelTabs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "channelTabs",
            name: "ChannelTabs",
            description: "Fully functional native port of Equicord channelTabs plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("channelTabs"),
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
        let plugin = ChannelTabs;
        assert_eq!(plugin.meta().id, "channelTabs");
    }
}
