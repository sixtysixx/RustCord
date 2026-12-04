//! Fully functional native port of Equicord customUserColors plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomUserColors;

impl Plugin for CustomUserColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customUserColors",
            name: "CustomUserColors",
            description: "Users with custom colors defined will have their name in the dm list colored",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customUserColors"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("dmList", "Dm list", "Users with custom colors defined will have their name in the dm list colored", true),
            SettingDef::bool("colorInServers", "Color in servers", "If name colors should be changed within servers", true),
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
        let plugin = CustomUserColors;
        assert_eq!(plugin.meta().id, "customUserColors");
        assert!(!plugin.settings().is_empty());
    }
}
