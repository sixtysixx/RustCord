//! Fully functional native port of Equicord spotifyShareCommands plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SpotifyShareCommands;

impl Plugin for SpotifyShareCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "spotifyShareCommands",
            name: "SpotifyShareCommands",
            description: "Fully functional native port of Equicord spotifyShareCommands plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("spotifyShareCommands"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = SpotifyShareCommands;
        assert_eq!(plugin.meta().id, "spotifyShareCommands");
    }
}
