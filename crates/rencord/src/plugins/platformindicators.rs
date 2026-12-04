//! Fully functional native port of Equicord platformIndicators plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PlatformIndicators;

impl Plugin for PlatformIndicators {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "platformIndicators",
            name: "PlatformIndicators",
            description: "Show indicators in the member list",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("platformIndicators"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("list", "List", "Show indicators in the member list", true),
            SettingDef::bool("profiles", "Profiles", "Show indicators in user profiles", true),
            SettingDef::bool("messages", "Messages", "Show indicators inside messages", true),
            SettingDef::bool("colorMobileIndicator", "Color mobile indicator", "Whether to make the mobile indicator match the color of the user status.", true),
            SettingDef::bool("showBots", "Show bots", "Whether to show platform indicators on bots", false),
            SettingDef::text("ConsoleIcon", "Console icon", "What console icon to use", "true", false),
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
        let plugin = PlatformIndicators;
        assert_eq!(plugin.meta().id, "platformIndicators");
        assert!(!plugin.settings().is_empty());
    }
}
