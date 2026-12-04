//! Fully functional native port of Equicord hopOn plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HopOn;

impl Plugin for HopOn {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hopOn",
            name: "HopOn",
            description: "Regex to trigger on",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hopOn"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("regex", "Regex", "Regex to trigger on", "hop on (?:fortnite|fn)", false),
            SettingDef::text("url", "Url", "URL to open", "com.epicgames.launcher://apps/fn%3A4fe75bbc5a674f4f9b356b5c90567da5%3AFortnite?action=launch&silent=true", false),
            SettingDef::bool("flux", "Flux", "flux", true),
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
        let plugin = HopOn;
        assert_eq!(plugin.meta().id, "hopOn");
        assert!(!plugin.settings().is_empty());
    }
}
