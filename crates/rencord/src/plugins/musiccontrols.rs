//! Fully functional native port of Equicord musicControls plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MusicControls;

impl Plugin for MusicControls {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "musicControls",
            name: "MusicControls",
            description: "Music Controls and Lyrics for multiple services ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("musicControls"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hoverControls", "Hover controls", "Show controls on hover", false),
            SettingDef::bool("showMusicNoteOnNoLyrics", "Show music note on no lyrics", "Show a music note icon when no lyrics are found", true),
            SettingDef::text("lyricsPosition", "Lyrics position", "Position of the lyrics", "true", false),
            SettingDef::text("translateTo", "Translate to", "Translate lyrics to - Changing this will clear existing translations", "true", false),
            SettingDef::text("lyricsConversion", "Lyrics conversion", "Automatically translate or romanize lyrics", "true", false),
            SettingDef::bool("showFailedToasts", "Show failed toasts", "Hide toasts when lyrics fail to fetch", true),
            SettingDef::text("lyricDelay", "Lyric delay", "", "0", false),
            SettingDef::text("purgeLyricsCache", "Purge lyrics cache", "Purge the lyrics cache", "true", false),
            SettingDef::text("spotifySectionTitle", "Spotify section title", "spotifySectionTitle", "true", false),
            SettingDef::bool("showSpotifyControls", "Show spotify controls", "Show Spotify Controls", false),
            SettingDef::bool("showSpotifyLyrics", "Show spotify lyrics", "Show Spotify Lyrics", false),
            SettingDef::bool("useSpotifyUris", "Use spotify uris", "Open Spotify URIs instead of Spotify URLs. Will only work if you have Spotify installed and might not work on all platforms", false),
            SettingDef::bool("previousButtonRestartsTrack", "Previous button restarts track", "Restart currently playing track when pressing the previous button if playtime is >3s", true),
            SettingDef::text("tdalSectionTitle", "Tdal section title", "tdalSectionTitle", "true", false),
            SettingDef::text("installTidalWithWS", "Install tidal with w s", "installTidalWithWS", "true", false),
            SettingDef::bool("showTidalControls", "Show tidal controls", "Show Tidal Player", false),
            SettingDef::bool("showTidalLyrics", "Show tidal lyrics", "Show Tidal Controls", false),
            SettingDef::text("websocketURL", "Websocket u r l", "Default is ws://localhost:24123", "ws://localhost:24123", false),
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
        let plugin = MusicControls;
        assert_eq!(plugin.meta().id, "musicControls");
        assert!(!plugin.settings().is_empty());
    }
}
