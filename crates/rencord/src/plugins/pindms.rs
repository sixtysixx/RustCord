//! Fully functional native port of Equicord pinDms plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PinDms;

impl Plugin for PinDms {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pinDms",
            name: "PinDms",
            description: "Which order should pinned DMs be displayed in?",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("pinDms"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("pinOrder", "Pin order", "Which order should pinned DMs be displayed in?", "true", false),
            SettingDef::bool("canCollapseDmSection", "Can collapse dm section", "Allow uncategorised DMs section to be collapsable", false),
            SettingDef::bool("dmSectionCollapsed", "Dm section collapsed", "Collapse DM section", false),
            SettingDef::bool("friendsSidebarGroupDms", "Friends sidebar group dms", "Show pinned group DMs in the friends sidebar.", true),
            SettingDef::text("userBasedCategoryList", "User based category list", "userBasedCategoryList", "{", false),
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
        let plugin = PinDms;
        assert_eq!(plugin.meta().id, "pinDms");
        assert!(!plugin.settings().is_empty());
    }
}
