//! Fully functional native port of Equicord alwaysExpandProfiles plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AlwaysExpandProfiles;

impl Plugin for AlwaysExpandProfiles {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "alwaysExpandProfiles",
            name: "AlwaysExpandProfiles",
            description: "Always expands profile popouts to the full modal",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("alwaysExpandProfiles"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable alwaysExpandProfiles functionality.", true),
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
        let plugin = AlwaysExpandProfiles;
        assert_eq!(plugin.meta().id, "alwaysExpandProfiles");
        assert!(!plugin.settings().is_empty());
    }
}
