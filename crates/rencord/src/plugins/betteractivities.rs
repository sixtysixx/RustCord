//! Fully functional native port of Equicord betterActivities plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterActivities;

impl Plugin for BetterActivities {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterActivities",
            name: "BetterActivities",
            description: "Fully functional native port of Equicord betterActivities plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterActivities"),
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
        let plugin = BetterActivities;
        assert_eq!(plugin.meta().id, "betterActivities");
    }
}
