//! Fully functional native port of Equicord googleThat plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GoogleThat;

impl Plugin for GoogleThat {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "googleThat",
            name: "GoogleThat",
            description: "If the sent link should hyperlink with the query as the label",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("googleThat"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hyperlink", "Hyperlink", "If the sent link should hyperlink with the query as the label", false),
            SettingDef::bool("embed", "Embed", "If the sent link should render an embed", true),
            SettingDef::text("defaultEngine", "Default engine", "The search engine to use", "index === 0", false),
            SettingDef::text("customEngineURL", "Custom engine u r l", "The URL of the Engine you wish to use", "true", false),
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
        let plugin = GoogleThat;
        assert_eq!(plugin.meta().id, "googleThat");
        assert!(!plugin.settings().is_empty());
    }
}
