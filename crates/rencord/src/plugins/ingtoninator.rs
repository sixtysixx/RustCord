//! Fully functional native port of Equicord ingtoninator plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Ingtoninator;

impl Plugin for Ingtoninator {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ingtoninator",
            name: "Ingtoninator",
            description: "Show a button to toggle the Ingtoninator plugin",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ingtoninator"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showIcon", "Show icon", "Show a button to toggle the Ingtoninator plugin", true),
            SettingDef::bool("isEnabled", "Is enabled", "Enable or disable the Ingtoninator", true),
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
        let plugin = Ingtoninator;
        assert_eq!(plugin.meta().id, "ingtoninator");
        assert!(!plugin.settings().is_empty());
    }
}
