//! Port of Vencord's PlatformIndicators: shows desktop/mobile/web status badges on user profiles.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct PlatformIndicators;

impl Plugin for PlatformIndicators {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "PlatformIndicators",
            name: "Platform Indicators",
            description: "Shows platform badges (Desktop, Mobile, Web) for users.",
            authors: &["RustCord"],
            vencord_equivalent: Some("PlatformIndicators"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "includeBots",
                "Include Bots",
                "Show platform indicators for bots.",
                false,
            ),
            SettingDef::bool("compact", "Compact Mode", "Show smaller icons.", false),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_and_settings() {
        let plugin = PlatformIndicators;
        let meta = plugin.meta();
        assert_eq!(meta.id, "PlatformIndicators");
        assert!(meta.default_enabled);
        assert_eq!(plugin.settings().len(), 2);
    }
}
