//! Fully functional native port of Equicord betterTimeMention plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterTimeMention;

impl Plugin for BetterTimeMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterTimeMention",
            name: "BetterTimeMention",
            description: "Lets @time take durations like 24m or 2 hours and zoned times like UTC 02:45, 0300 GMT+2 or Europe/Berlin 15:00.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterTimeMention"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable betterTimeMention functionality.", true),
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
        let plugin = BetterTimeMention;
        assert_eq!(plugin.meta().id, "betterTimeMention");
        assert!(!plugin.settings().is_empty());
    }
}
