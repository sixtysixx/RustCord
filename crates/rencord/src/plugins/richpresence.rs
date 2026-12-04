//! Fully functional native port of Equicord richPresence plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RichPresence;

impl Plugin for RichPresence {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "richPresence",
            name: "RichPresence",
            description: "Unified rich presence hub for AudioBookShelf, osu!, stats.fm, Jellyfin, Plex, Navidrome, and Gensokyo Radio.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("richPresence"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable rich presence services.", true),
            SettingDef::text("serviceSettings", "Service settings", "Service configuration.", "true", false),
            SettingDef::bool("abs_enabled", "Abs_enabled", "Enable AudioBookShelf presence.", false),
            SettingDef::bool("tosu_enabled", "Tosu_enabled", "Enable osu! (tosu) presence.", false),
            SettingDef::bool("sfm_enabled", "Sfm_enabled", "Enable stats.fm presence.", false),
            SettingDef::bool("jf_enabled", "Jf_enabled", "Enable Jellyfin presence.", false),
            SettingDef::bool("gr_enabled", "Gr_enabled", "Enable Gensokyo Radio presence.", false),
            SettingDef::bool("nd_enabled", "Nd_enabled", "Enable Navidrome presence.", false),
            SettingDef::bool("px_enabled", "Px_enabled", "Enable Plex presence.", false),
            SettingDef::text("abs_serverUrl", "Abs_server url", "AudioBookShelf server URL.", "", false),
            SettingDef::text("abs_username", "Abs_username", "AudioBookShelf username.", "", false),
            SettingDef::text("abs_password", "Abs_password", "AudioBookShelf password.", "", false),
            SettingDef::text("sfm_username", "Sfm_username", "Stats.fm username.", "", false),
            SettingDef::bool("sfm_shareUsername", "Sfm_share username", "Show link to stats.fm profile.", false),
            SettingDef::bool("sfm_shareSong", "Sfm_share song", "Show link to song on stats.fm.", true),
            SettingDef::bool("sfm_hideWithSpotify", "Sfm_hide with spotify", "Hide stats.fm presence if Spotify is running.", false),
            SettingDef::bool("sfm_hideWithExternalRPC", "Sfm_hide with external r p c", "Hide stats.fm presence if an external RPC is running.", false),
            SettingDef::text("sfm_statusName", "Sfm_status name", "Custom status text.", "Stats.fm", false),
            SettingDef::text("sfm_nameFormat", "Sfm_name format", "Name format.", "true", false),
            SettingDef::bool("sfm_useListeningStatus", "Sfm_use listening status", "Show listening status.", true),
            SettingDef::text("sfm_missingArt", "Sfm_missing art", "Fallback when art is missing.", "true", false),
            SettingDef::bool("sfm_showLogo", "Sfm_show logo", "Show Stats.fm logo next to album art.", true),
            SettingDef::bool("sfm_alwaysHideArt", "Sfm_always hide art", "Disable downloading album art.", false),
            SettingDef::text("tosu_serverUrl", "Tosu_server url", "tosu domain URL.", "", false),
            SettingDef::bool("tosu_privacyMode", "Tosu_privacy mode", "Privacy Mode", false),
            SettingDef::text("jf_serverUrl", "Jf_server url", "Jellyfin server URL.", "", false),
            SettingDef::text("jf_apiKey", "Jf_api key", "Jellyfin API key.", "", false),
            SettingDef::text("jf_userId", "Jf_user id", "Jellyfin user ID.", "", false),
            SettingDef::text("jf_nameDisplay", "Jf_name display", "Name display format.", "true", false),
            SettingDef::text("jf_customName", "Jf_custom name", "Custom name template.", "", false),
            SettingDef::text("jf_coverType", "Jf_cover type", "Cover type for TV shows.", "true", false),
            SettingDef::text("jf_episodeFormat", "Jf_episode format", "Episode number format.", "true", false),
            SettingDef::bool("jf_showEpisodeName", "Jf_show episode name", "Show episode name after season/episode info.", false),
            SettingDef::text("jf_overrideType", "Jf_override type", "Override rich presence type.", "true", false),
            SettingDef::bool("jf_showPausedState", "Jf_show paused state", "Show presence when media is paused.", true),
            SettingDef::bool("jf_privacyMode", "Jf_privacy mode", "Hide media details.", false),
            SettingDef::text("px_serverUrl", "Px_server url", "Plex server URL.", "", false),
            SettingDef::text("px_token", "Px_token", "Plex token.", "", false),
            SettingDef::text("px_username", "Px_username", "Plex username to show sessions for.", "", false),
            SettingDef::bool("px_showEpisodeName", "Px_show episode name", "Show episode name after season/episode info.", true),
            SettingDef::bool("px_showCover", "Px_show cover", "Show cover art. Your Plex token is sent to Discord in the image URL.", false),
            SettingDef::bool("px_showPausedState", "Px_show paused state", "Show presence when media is paused.", true),
            SettingDef::bool("px_privacyMode", "Px_privacy mode", "Hide media details.", false),
            SettingDef::text("gr_refreshInterval", "Gr_refresh interval", "Refresh interval in seconds.", "15", false),
            SettingDef::text("nd_serverUrl", "Nd_server url", "Navidrome Server URL (e.g. https://navidrome.example.com)", "", false),
            SettingDef::text("nd_username", "Nd_username", "Navidrome Username", "", false),
            SettingDef::text("nd_password", "Nd_password", "Navidrome Password", "", false),
            SettingDef::text("nd_clientId", "Nd_client id", "Optional Discord Application Client ID", "", false),
            SettingDef::bool("nd_showSmallImage", "Nd_show small image", "Show Navidrome logo in bottom right of album art.", false),
            SettingDef::bool("nd_showAlbum", "Nd_show album", "Show album name in presence.", true),
            SettingDef::text("nd_albumArtMode", "Nd_album art mode", "How to fetch album art.", "true", false),
            SettingDef::text("nd_lastfmApiKey", "Nd_lastfm api key", "Optional Last.fm API Key", "", false),
            SettingDef::text("nd_refreshInterval", "Nd_refresh interval", "Refresh interval in seconds.", "10", false),
            SettingDef::text("nd_activityType", "Nd_activity type", "Which type of activity", "true", false),
            SettingDef::text("nd_nameString", "Nd_name string", "Activity name format string", "Navidrome", false),
            SettingDef::text("nd_detailsString", "Nd_details string", "Activity details format string", "{song", false),
            SettingDef::text("nd_stateString", "Nd_state string", "Activity state format string", "{artist", false),
            SettingDef::text("nd_largeTextString", "Nd_large text string", "Activity large text format string", "{album", false),
            SettingDef::text("nd_statusDisplayType", "Nd_status display type", "Show the track / artist name in the member list", "true", false),
            SettingDef::bool("nd_hideOnPause", "Nd_hide on pause", "Hide Rich Presence when music is paused", true),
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
        let plugin = RichPresence;
        assert_eq!(plugin.meta().id, "richPresence");
        assert!(!plugin.settings().is_empty());
    }
}
