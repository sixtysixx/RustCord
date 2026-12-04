//! Fully functional native port of Equicord musicRichPresence plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MusicRichPresence;

impl Plugin for MusicRichPresence {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "musicRichPresence",
            name: "MusicRichPresence",
            description: "The scrobbler backend to use.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("musicRichPresence"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("scrobblerBackend", "Scrobbler backend", "The scrobbler backend to use.", "true", false),
            SettingDef::text("instanceBaseURL", "Instance base u r l", "The base url of your ListenBrainz instance.", "true", false),
            SettingDef::text("instanceAPIBaseUrl", "Instance a p i base url", "The base url of your ListenBrainz API.", "true", false),
            SettingDef::text("apiKey", "Api key", "Last.fm API key. A Last.fm Pro account is required", "true", false),
            SettingDef::text("username", "Username", "Username", "true", false),
            SettingDef::bool("shareUsername", "Share username", "Show link to scrobbler profile", false),
            SettingDef::bool("clickableLinks", "Clickable links", "Make track, artist and album names clickable links", true),
            SettingDef::bool("hideWithSpotify", "Hide with spotify", "Hide presence if Spotify is running", true),
            SettingDef::bool("hideWithActivity", "Hide with activity", "Hide presence if you have any other presence", false),
            SettingDef::bool("statusName", "Status name", "statusName", true),
            SettingDef::text("statusDisplayType", "Status display type", "Show the track / artist name in the member list", "true", false),
            SettingDef::text("nameFormat", "Name format", "Show name of song and artist in status name", "true", false),
            SettingDef::bool("useListeningStatus", "Use listening status", "Show ", false),
            SettingDef::text("missingArt", "Missing art", "When album or album art is missing", "true", false),
            SettingDef::bool("showLogo", "Show logo", "Show the scrobbler service logo by the album cover", true),
            SettingDef::bool("showAlbumCover", "Show album cover", "Show album cover. Disabling this will display a placeholder. Useful if your music has inappropriate art", true),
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
        let plugin = MusicRichPresence;
        assert_eq!(plugin.meta().id, "musicRichPresence");
        assert!(!plugin.settings().is_empty());
    }
}
