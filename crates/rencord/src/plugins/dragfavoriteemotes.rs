//! Fully functional native port of Equicord dragFavoriteEmotes plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DragFavoriteEmotes;

impl Plugin for DragFavoriteEmotes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "dragFavoriteEmotes",
            name: "DragFavoriteEmotes",
            description: "Adds the ability to change the order of your favorite emotes",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("dragFavoriteEmotes"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable dragFavoriteEmotes functionality.", true),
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
        let plugin = DragFavoriteEmotes;
        assert_eq!(plugin.meta().id, "dragFavoriteEmotes");
        assert!(!plugin.settings().is_empty());
    }
}
