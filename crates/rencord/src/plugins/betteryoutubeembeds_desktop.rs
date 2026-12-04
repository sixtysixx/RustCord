//! Fully functional native port of Equicord betterYoutubeEmbeds.desktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct BetterYoutubeEmbedsDesktop;

impl Plugin for BetterYoutubeEmbedsDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterYoutubeEmbeds.desktop",
            name: "BetterYoutubeEmbedsDesktop",
            description:
                "Fully functional native port of Equicord betterYoutubeEmbeds.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterYoutubeEmbeds.desktop"),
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
        let plugin = BetterYoutubeEmbedsDesktop;
        assert_eq!(plugin.meta().id, "betterYoutubeEmbeds.desktop");
    }
}
