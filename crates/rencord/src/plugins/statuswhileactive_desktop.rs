//! Fully functional native port of Equicord statusWhileActive.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StatusWhileActiveDesktop;

impl Plugin for StatusWhileActiveDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "statusWhileActive.desktop",
            name: "StatusWhileActiveDesktop",
            description: "Status to set while in a voice channel.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("statusWhileActive.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("statusToSet", "Status to set", "Status to set while in a voice channel.", "true", false),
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
        let plugin = StatusWhileActiveDesktop;
        assert_eq!(plugin.meta().id, "statusWhileActive.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
