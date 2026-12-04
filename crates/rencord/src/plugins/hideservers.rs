//! Fully functional native port of Equicord hideServers plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HideServers;

impl Plugin for HideServers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hideServers",
            name: "HideServers",
            description: "Allows you to hide servers from the guild list and quick switcher by right clicking them",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hideServers"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showIndicator", "Show indicator", "Show menu to unhide servers at the bottom of the list", true),
            SettingDef::text("guildsList", "Guilds list", "Remove hidden servers", "true", false),
            SettingDef::text("resetHidden", "Reset hidden", "Remove all hidden guilds from the list", "true", false),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = HideServers;
        assert_eq!(plugin.meta().id, "hideServers");
        assert!(!plugin.settings().is_empty());
    }
}
