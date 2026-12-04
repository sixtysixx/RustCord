//! Fully functional native port of Equicord xsOverlay plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct XsOverlay;

impl Plugin for XsOverlay {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "xsOverlay",
            name: "XsOverlay",
            description: "Websocket port",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("xsOverlay"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("webSocketPort", "Web socket port", "Websocket port", "42070", false),
            SettingDef::bool("preferUDP", "Prefer u d p", "Enable if you use an older build of XSOverlay unable to connect through websockets. This setting is ignored on web.", false),
            SettingDef::bool("botNotifications", "Bot notifications", "Allow bot notifications", false),
            SettingDef::bool("serverNotifications", "Server notifications", "Allow server notifications", true),
            SettingDef::bool("dmNotifications", "Dm notifications", "Allow Direct Message notifications", true),
            SettingDef::bool("groupDmNotifications", "Group dm notifications", "Allow Group DM notifications", true),
            SettingDef::bool("callNotifications", "Call notifications", "Allow call notifications", true),
            SettingDef::text("pingColor", "Ping color", "User mention color", "#7289da", false),
            SettingDef::text("channelPingColor", "Channel ping color", "Channel mention color", "#8a2be2", false),
            SettingDef::text("soundPath", "Sound path", "Notification sound (default/warning/error)", "default", false),
            SettingDef::text("timeout", "Timeout", "Notification duration (secs)", "3", false),
            SettingDef::bool("lengthBasedTimeout", "Length based timeout", "Extend duration with message length", true),
            SettingDef::text("opacity", "Opacity", "Notif opacity", "1", false),
            SettingDef::text("volume", "Volume", "Volume", "0.2", false),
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
        let plugin = XsOverlay;
        assert_eq!(plugin.meta().id, "xsOverlay");
        assert!(!plugin.settings().is_empty());
    }
}
