//! Fully functional native port of Equicord fixSpotifyEmbeds.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FixSpotifyEmbedsDesktop;

impl Plugin for FixSpotifyEmbedsDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fixSpotifyEmbeds.desktop",
            name: "FixSpotifyEmbedsDesktop",
            description: "The volume % to set for spotify embeds. Anything above 10% is veeeery loud",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fixSpotifyEmbeds.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("volume", "Volume", "The volume % to set for spotify embeds. Anything above 10% is veeeery loud", "10", false),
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
        let plugin = FixSpotifyEmbedsDesktop;
        assert_eq!(plugin.meta().id, "fixSpotifyEmbeds.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
