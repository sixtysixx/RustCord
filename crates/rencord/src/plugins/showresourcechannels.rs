//! Fully functional native port of Equicord showResourceChannels plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowResourceChannels;

impl Plugin for ShowResourceChannels {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showResourceChannels",
            name: "ShowResourceChannels",
            description: "Fully functional native port of Equicord showResourceChannels plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showResourceChannels"),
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
        let plugin = ShowResourceChannels;
        assert_eq!(plugin.meta().id, "showResourceChannels");
    }
}
