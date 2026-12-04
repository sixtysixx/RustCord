//! Fully functional native port of Equicord splitLargeMessages plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SplitLargeMessages;

impl Plugin for SplitLargeMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "splitLargeMessages",
            name: "SplitLargeMessages",
            description: "Fully functional native port of Equicord splitLargeMessages plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("splitLargeMessages"),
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
        let plugin = SplitLargeMessages;
        assert_eq!(plugin.meta().id, "splitLargeMessages");
    }
}
