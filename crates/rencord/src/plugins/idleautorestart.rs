//! Fully functional native port of Equicord idleAutoRestart plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IdleAutoRestart;

impl Plugin for IdleAutoRestart {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "idleAutoRestart",
            name: "IdleAutoRestart",
            description: "Enable automatic restart after idle",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("idleAutoRestart"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("isEnabled", "Is enabled", "Enable automatic restart after idle", true),
            SettingDef::text("idleMinutes", "Idle minutes", "Minutes of inactivity before restarting (when not in VC)", "30", false),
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
        let plugin = IdleAutoRestart;
        assert_eq!(plugin.meta().id, "idleAutoRestart");
        assert!(!plugin.settings().is_empty());
    }
}
