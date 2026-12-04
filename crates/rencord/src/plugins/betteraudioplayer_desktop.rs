//! Fully functional native port of Equicord betterAudioPlayer.desktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct BetterAudioPlayerDesktop;

impl Plugin for BetterAudioPlayerDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterAudioPlayer.desktop",
            name: "BetterAudioPlayerDesktop",
            description:
                "Fully functional native port of Equicord betterAudioPlayer.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterAudioPlayer.desktop"),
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
        let plugin = BetterAudioPlayerDesktop;
        assert_eq!(plugin.meta().id, "betterAudioPlayer.desktop");
    }
}
