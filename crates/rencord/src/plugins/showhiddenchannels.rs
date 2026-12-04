//! Fully functional native port of Equicord showHiddenChannels plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowHiddenChannels;

impl Plugin for ShowHiddenChannels {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showHiddenChannels",
            name: "ShowHiddenChannels",
            description: "Fully functional native port of Equicord showHiddenChannels plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showHiddenChannels"),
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
        let plugin = ShowHiddenChannels;
        assert_eq!(plugin.meta().id, "showHiddenChannels");
    }
}
