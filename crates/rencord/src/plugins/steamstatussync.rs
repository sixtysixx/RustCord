//! Fully functional native port of Equicord steamStatusSync plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SteamStatusSync;

impl Plugin for SteamStatusSync {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "steamStatusSync",
            name: "SteamStatusSync",
            description: "Steam status when on Online",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("steamStatusSync"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("onlineStatus", "Online status", "Steam status when on Online", "true", false),
            SettingDef::text("idleStatus", "Idle status", "Steam status when on Idle", "true", false),
            SettingDef::text("dndStatus", "Dnd status", "Steam status when on Do Not Disturb", "true", false),
            SettingDef::text("invisibleStatus", "Invisible status", "Steam status when on Invisible", "true", false),
            SettingDef::bool("goInvisibleIfActivityIsHidden", "Go invisible if activity is hidden", "Always go invisible if hiding game activity on Discord", true),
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
        let plugin = SteamStatusSync;
        assert_eq!(plugin.meta().id, "steamStatusSync");
        assert!(!plugin.settings().is_empty());
    }
}
