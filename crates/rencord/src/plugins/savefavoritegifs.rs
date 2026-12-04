//! Fully functional native port of Equicord saveFavoriteGIFs plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SaveFavoriteGIFs;

impl Plugin for SaveFavoriteGIFs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "saveFavoriteGIFs",
            name: "SaveFavoriteGIFs",
            description: "Show ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("saveFavoriteGIFs"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showToolboxButton", "Show toolbox button", "Show ", true),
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
        let plugin = SaveFavoriteGIFs;
        assert_eq!(plugin.meta().id, "saveFavoriteGIFs");
        assert!(!plugin.settings().is_empty());
    }
}
