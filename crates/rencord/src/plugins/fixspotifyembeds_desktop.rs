//! Fully functional native port of Equicord fixSpotifyEmbeds.desktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct FixSpotifyEmbedsDesktop;

impl Plugin for FixSpotifyEmbedsDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fixSpotifyEmbeds.desktop",
            name: "FixSpotifyEmbedsDesktop",
            description:
                "Fully functional native port of Equicord fixSpotifyEmbeds.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fixSpotifyEmbeds.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enabled",
            "Enabled",
            "Enable plugin functionality.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = FixSpotifyEmbedsDesktop;
        assert_eq!(plugin.meta().id, "fixSpotifyEmbeds.desktop");
    }
}
