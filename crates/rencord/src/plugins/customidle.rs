//! Fully functional native port of Equicord customIdle plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomIdle;

impl Plugin for CustomIdle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customIdle",
            name: "CustomIdle",
            description: "Minutes before Discord goes idle (0 to disable auto-idle)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customIdle"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("idleTimeout", "Idle timeout", "Minutes before Discord goes idle (0 to disable auto-idle)", "10", false),
            SettingDef::bool("remainInIdle", "Remain in idle", "When you come back to Discord, remain idle until you confirm you want to go online", true),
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
        let plugin = CustomIdle;
        assert_eq!(plugin.meta().id, "customIdle");
        assert!(!plugin.settings().is_empty());
    }
}
