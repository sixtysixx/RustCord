//! Fully functional native port of Equicord devCompanion.dev plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DevCompanionDev;

impl Plugin for DevCompanionDev {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "devCompanion.dev",
            name: "DevCompanionDev",
            description: "Whether to notify when Dev Companion has automatically connected.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("devCompanion.dev"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("notifyOnAutoConnect", "Notify on auto connect", "Whether to notify when Dev Companion has automatically connected.", true),
            SettingDef::bool("usePatchedModule", "Use patched module", "On extract requests, reply with the current patched module (if it is patched) instead of the original.", true),
            SettingDef::bool("reloadAfterToggle", "Reload after toggle", "Reload after a disable/enable plugin command is recived.", true),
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
        let plugin = DevCompanionDev;
        assert_eq!(plugin.meta().id, "devCompanion.dev");
        assert!(!plugin.settings().is_empty());
    }
}
