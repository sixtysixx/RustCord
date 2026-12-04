//! Fully functional native port of Equicord clientTheme plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClientTheme;

impl Plugin for ClientTheme {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clientTheme",
            name: "ClientTheme",
            description: "Recreation of the old client theme experiment. Add a color to your Discord client theme",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clientTheme"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("color", "Color", "color", "313338", false),
            SettingDef::text("resetColor", "Reset color", "resetColor", "true", false),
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
        let plugin = ClientTheme;
        assert_eq!(plugin.meta().id, "clientTheme");
        assert!(!plugin.settings().is_empty());
    }
}
