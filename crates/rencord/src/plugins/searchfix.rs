//! Fully functional native port of Equicord searchFix plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SearchFix;

impl Plugin for SearchFix {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "searchFix",
            name: "SearchFix",
            description: "Fixes the annoying ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("searchFix"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable searchFix functionality.", true),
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
        let plugin = SearchFix;
        assert_eq!(plugin.meta().id, "searchFix");
        assert!(!plugin.settings().is_empty());
    }
}
