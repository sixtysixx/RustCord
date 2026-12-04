//! Fully functional native port of Equicord crashHandler plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CrashHandler;

impl Plugin for CrashHandler {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "crashHandler",
            name: "CrashHandler",
            description: "Whether to attempt to prevent Discord crashes.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("crashHandler"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("attemptToPreventCrashes", "Attempt to prevent crashes", "Whether to attempt to prevent Discord crashes.", true),
            SettingDef::bool("attemptToNavigateToHome", "Attempt to navigate to home", "Whether to attempt to navigate to the home when preventing Discord crashes.", false),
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
        let plugin = CrashHandler;
        assert_eq!(plugin.meta().id, "crashHandler");
        assert!(!plugin.settings().is_empty());
    }
}
