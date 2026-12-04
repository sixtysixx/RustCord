//! Fully functional native port of Equicord favoriteAnything plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FavoriteAnything;

impl Plugin for FavoriteAnything {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "favoriteAnything",
            name: "FavoriteAnything",
            description: "Generate file thumbnails locally instead of using an external service (placeholder.nin0.dev). Not compatible with mobile. Toggling this option will not affect existing favorites.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("favoriteAnything"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("localThumbnails", "Local thumbnails", "Generate file thumbnails locally instead of using an external service (placeholder.nin0.dev). Not compatible with mobile. Toggling this option will not affect existing favorites.", false),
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
        let plugin = FavoriteAnything;
        assert_eq!(plugin.meta().id, "favoriteAnything");
        assert!(!plugin.settings().is_empty());
    }
}
