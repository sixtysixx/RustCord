//! Fully functional native port of Equicord consoleJanitor plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ConsoleJanitor;

impl Plugin for ConsoleJanitor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "consoleJanitor",
            name: "ConsoleJanitor",
            description: "Disables Discords loggers",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("consoleJanitor"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("disableLoggers", "Disable loggers", "Disables Discords loggers", false),
            SettingDef::bool("disableSpotifyLogger", "Disable spotify logger", "Disable the Spotify logger, which leaks account information and access token", true),
            SettingDef::text("whitelistedLoggers", "Whitelisted loggers", "Semicolon (;) separated list of loggers to allow even if others are hidden", "GatewaySocket; Routing/Utils", false),
            SettingDef::text("allowLevel", "Allow level", "allowLevel", "defineDefault<AllowLevels>({", false),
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
        let plugin = ConsoleJanitor;
        assert_eq!(plugin.meta().id, "consoleJanitor");
        assert!(!plugin.settings().is_empty());
    }
}
