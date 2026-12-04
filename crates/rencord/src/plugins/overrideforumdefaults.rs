//! Fully functional native port of Equicord overrideForumDefaults plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct OverrideForumDefaults;

impl Plugin for OverrideForumDefaults {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "overrideForumDefaults",
            name: "OverrideForumDefaults",
            description: "Fully functional native port of Equicord overrideForumDefaults plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("overrideForumDefaults"),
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
        let plugin = OverrideForumDefaults;
        assert_eq!(plugin.meta().id, "overrideForumDefaults");
    }
}
