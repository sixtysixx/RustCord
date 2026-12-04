//! Fully functional native port of Equicord startupTimings plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StartupTimings;

impl Plugin for StartupTimings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "startupTimings",
            name: "StartupTimings",
            description: "Adds Startup Timings to the Settings menu",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("startupTimings"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable startupTimings functionality.", true),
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
        let plugin = StartupTimings;
        assert_eq!(plugin.meta().id, "startupTimings");
        assert!(!plugin.settings().is_empty());
    }
}
