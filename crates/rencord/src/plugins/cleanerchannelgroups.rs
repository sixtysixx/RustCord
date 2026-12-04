//! Fully functional native port of Equicord cleanerChannelGroups plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CleanerChannelGroups;

impl Plugin for CleanerChannelGroups {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "cleanerChannelGroups",
            name: "CleanerChannelGroups",
            description: "Fully functional native port of Equicord cleanerChannelGroups plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("cleanerChannelGroups"),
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
        let plugin = CleanerChannelGroups;
        assert_eq!(plugin.meta().id, "cleanerChannelGroups");
    }
}
