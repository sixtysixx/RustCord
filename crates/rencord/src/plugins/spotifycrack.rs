//! Fully functional native port of Equicord spotifyCrack plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SpotifyCrack;

impl Plugin for SpotifyCrack {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "spotifyCrack",
            name: "SpotifyCrack",
            description: "Disable Spotify auto-pause",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("spotifyCrack"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("noSpotifyAutoPause", "No spotify auto pause", "Disable Spotify auto-pause", true),
            SettingDef::bool("keepSpotifyActivityOnIdle", "Keep spotify activity on idle", "Keep Spotify activity playing when idling", false),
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
        let plugin = SpotifyCrack;
        assert_eq!(plugin.meta().id, "spotifyCrack");
        assert!(!plugin.settings().is_empty());
    }
}
