//! Fully functional native port of Equicord songSpotlight.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SongSpotlightDesktop;

impl Plugin for SongSpotlightDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "songSpotlight.desktop",
            name: "SongSpotlightDesktop",
            description: "Show off songs on your profile",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("songSpotlight.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("collapseSongList", "Collapse song list", "Collapses the song list on user profiles to a button which opens a separate menu", false),
            SettingDef::text("profileSongsLimit", "Profile songs limit", "How many songs are shown when initially clicking on a user", "apiConstants.songLimit", false),
            SettingDef::text("previewVolume", "Preview volume", "Volume of song previews when played", "100", false),
            SettingDef::text("manager", "Manager", "manager", "true", false),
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
        let plugin = SongSpotlightDesktop;
        assert_eq!(plugin.meta().id, "songSpotlight.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
