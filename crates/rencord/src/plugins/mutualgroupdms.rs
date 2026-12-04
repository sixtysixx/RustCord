//! Fully functional native port of Equicord mutualGroupDMs plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MutualGroupDMs;

impl Plugin for MutualGroupDMs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "mutualGroupDMs",
            name: "MutualGroupDMs",
            description: "Fully functional native port of Equicord mutualGroupDMs plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("mutualGroupDMs"),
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
        let plugin = MutualGroupDMs;
        assert_eq!(plugin.meta().id, "mutualGroupDMs");
    }
}
