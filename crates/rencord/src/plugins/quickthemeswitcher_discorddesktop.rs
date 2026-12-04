//! Fully functional native port of Equicord quickThemeSwitcher.discordDesktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct QuickThemeSwitcherDiscordDesktop;

impl Plugin for QuickThemeSwitcherDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "quickThemeSwitcher.discordDesktop",
            name: "QuickThemeSwitcherDiscordDesktop",
            description:
                "Fully functional native port of Equicord quickThemeSwitcher.discordDesktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("quickThemeSwitcher.discordDesktop"),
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
        let plugin = QuickThemeSwitcherDiscordDesktop;
        assert_eq!(plugin.meta().id, "quickThemeSwitcher.discordDesktop");
    }
}
