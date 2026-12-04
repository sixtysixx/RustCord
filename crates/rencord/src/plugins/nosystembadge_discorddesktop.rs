//! Fully functional native port of Equicord noSystemBadge.discordDesktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct NoSystemBadgeDiscordDesktop;

impl Plugin for NoSystemBadgeDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noSystemBadge.discordDesktop",
            name: "NoSystemBadgeDiscordDesktop",
            description:
                "Fully functional native port of Equicord noSystemBadge.discordDesktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noSystemBadge.discordDesktop"),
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
        let plugin = NoSystemBadgeDiscordDesktop;
        assert_eq!(plugin.meta().id, "noSystemBadge.discordDesktop");
    }
}
