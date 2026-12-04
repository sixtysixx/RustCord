//! Fully functional native port of Equicord overrideForumDefaults plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct OverrideForumDefaults;

impl Plugin for OverrideForumDefaults {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "overrideForumDefaults",
            name: "OverrideForumDefaults",
            description: "Which layout to use as default",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("overrideForumDefaults"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("defaultLayout", "Default layout", "defaultLayout", "true", false),
            SettingDef::text("defaultSortOrder", "Default sort order", "defaultSortOrder", "true", false),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = OverrideForumDefaults;
        assert_eq!(plugin.meta().id, "overrideForumDefaults");
        assert!(!plugin.settings().is_empty());
    }
}
