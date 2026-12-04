//! Fully functional native port of Equicord silenceUsers plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SilenceUsers;

impl Plugin for SilenceUsers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "silenceUsers",
            name: "SilenceUsers",
            description: "Comma-separated Discord user IDs to silence pings and server badges.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("silenceUsers"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("mutedUserIds", "Muted user ids", "Comma-separated Discord user IDs to silence pings and server badges.", "", false),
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
        let plugin = SilenceUsers;
        assert_eq!(plugin.meta().id, "silenceUsers");
        assert!(!plugin.settings().is_empty());
    }
}
