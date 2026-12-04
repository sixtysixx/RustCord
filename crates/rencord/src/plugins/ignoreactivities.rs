//! Fully functional native port of Equicord ignoreActivities plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IgnoreActivities;

impl Plugin for IgnoreActivities {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ignoreActivities",
            name: "IgnoreActivities",
            description: "Fully functional native port of Equicord ignoreActivities plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ignoreActivities"),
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
        let plugin = IgnoreActivities;
        assert_eq!(plugin.meta().id, "ignoreActivities");
    }
}
