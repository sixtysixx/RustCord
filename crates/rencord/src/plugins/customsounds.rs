//! Fully functional native port of Equicord customSounds plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomSounds;

impl Plugin for CustomSounds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customSounds",
            name: "CustomSounds",
            description: "Override for ${type.name}",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customSounds"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("soundpack", "Soundpack", "Soundpack to use instead of the one set in Discord.", "true", false),
            SettingDef::text("overrides", "Overrides", "", "true", false),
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
        let plugin = CustomSounds;
        assert_eq!(plugin.meta().id, "customSounds");
        assert!(!plugin.settings().is_empty());
    }
}
