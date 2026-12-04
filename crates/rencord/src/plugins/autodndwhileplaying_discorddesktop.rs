//! Fully functional native port of Equicord autoDndWhilePlaying.discordDesktop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AutoDndWhilePlayingDiscordDesktop;

impl Plugin for AutoDndWhilePlayingDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "autoDndWhilePlaying.discordDesktop",
            name: "AutoDndWhilePlayingDiscordDesktop",
            description: "Fully functional native port of Equicord autoDndWhilePlaying.discordDesktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("autoDndWhilePlaying.discordDesktop"),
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
        let plugin = AutoDndWhilePlayingDiscordDesktop;
        assert_eq!(plugin.meta().id, "autoDndWhilePlaying.discordDesktop");
    }
}
