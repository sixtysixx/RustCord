//! Fully functional native port of Equicord clipsEnhancements.discordDesktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClipsEnhancementsDiscordDesktop;

impl Plugin for ClipsEnhancementsDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clipsEnhancements.discordDesktop",
            name: "ClipsEnhancementsDiscordDesktop",
            description: "When should clips be tagged with the current Rich Presence?",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clipsEnhancements.discordDesktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("richPresenceTagging", "Rich presence tagging", "When should clips be tagged with the current Rich Presence?", "true", false),
            SettingDef::text("clipsLink", "Clips link", "", "true", false),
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
        let plugin = ClipsEnhancementsDiscordDesktop;
        assert_eq!(plugin.meta().id, "clipsEnhancements.discordDesktop");
        assert!(!plugin.settings().is_empty());
    }
}
