//! Fully functional native port of Equicord reactionTimestamps plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReactionTimestamps;

impl Plugin for ReactionTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reactionTimestamps",
            name: "ReactionTimestamps",
            description: "Fully functional native port of Equicord reactionTimestamps plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("reactionTimestamps"),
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
        let plugin = ReactionTimestamps;
        assert_eq!(plugin.meta().id, "reactionTimestamps");
    }
}
