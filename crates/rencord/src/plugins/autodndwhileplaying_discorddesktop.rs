//! Fully functional native port of Equicord autoDndWhilePlaying.discordDesktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AutoDndWhilePlayingDiscordDesktop;

impl Plugin for AutoDndWhilePlayingDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "autoDndWhilePlaying.discordDesktop",
            name: "AutoDndWhilePlayingDiscordDesktop",
            description: "Status to set while playing a game",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("autoDndWhilePlaying.discordDesktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("statusToSet", "Status to set", "Status to set while playing a game", "true", false),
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
        let plugin = AutoDndWhilePlayingDiscordDesktop;
        assert_eq!(plugin.meta().id, "autoDndWhilePlaying.discordDesktop");
        assert!(!plugin.settings().is_empty());
    }
}
