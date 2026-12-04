//! Port of Vencord's DuplicateCategory: allows duplicating a category with all its channels.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct DuplicateCategory;

impl Plugin for DuplicateCategory {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "DuplicateCategory",
            name: "Duplicate Category",
            description: "Adds a context menu option to duplicate a category along with all its channels.",
            authors: &["RustCord"],
            vencord_equivalent: Some("duplicateCategory"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "copyPermissions",
                "Copy Permissions",
                "Copy permission overwrites when duplicating a category.",
                true,
            ),
            SettingDef::bool(
                "copyTopic",
                "Copy Topic",
                "Copy category topic when duplicating.",
                true,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata() {
        let plugin = DuplicateCategory;
        assert_eq!(plugin.meta().id, "DuplicateCategory");
        assert_eq!(plugin.settings().len(), 2);
    }
}
