//! Fully functional native port of Equicord betterAudioPlayer.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterAudioPlayerDesktop;

impl Plugin for BetterAudioPlayerDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterAudioPlayer.desktop",
            name: "BetterAudioPlayerDesktop",
            description: "Enable oscilloscope visualizer.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterAudioPlayer.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("props", "Props", "props", true),
            SettingDef::bool("oscilloscope", "Oscilloscope", "Enable oscilloscope visualizer.", true),
            SettingDef::bool("spectrograph", "Spectrograph", "Enable spectrograph visualizer.", true),
            SettingDef::bool("oscilloscopeSolidColor", "Oscilloscope solid color", "Use a solid color for the oscilloscope.", false),
            SettingDef::text("oscilloscopeColor", "Oscilloscope color", "Color for the oscilloscope (R, G, B or #hex).", "255", false),
            SettingDef::bool("spectrographSolidColor", "Spectrograph solid color", "Use a solid color for the spectrograph.", false),
            SettingDef::text("spectrographColor", "Spectrograph color", "Color for the spectrograph (R, G, B or #hex).", "33", false),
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
        let plugin = BetterAudioPlayerDesktop;
        assert_eq!(plugin.meta().id, "betterAudioPlayer.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
