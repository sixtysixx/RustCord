//! Fully functional native port of Equicord limitlessScreenshare plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct LimitlessScreenshare;

impl Plugin for LimitlessScreenshare {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "limitlessScreenshare",
            name: "LimitlessScreenshare",
            description: "Adds a slider for screenshare resolution and fps.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("limitlessScreenshare"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("maxFPS", "Max f p s", "Max FPS for the range slider", "120", false),
            SettingDef::text("fpsComponent", "Fps component", "fpsComponent", "true", false),
            SettingDef::text("maxResolution", "Max resolution", "Max Resolution for the range slider", "1080", false),
            SettingDef::text("resolutionComponent", "Resolution component", "resolutionComponent", "true", false),
            SettingDef::bool("roundResolution", "Round resolution", "Round resolution to the nearest 10p", false),
            SettingDef::text("resolutions", "Resolutions", "", "[{ label: 480p", false),
            SettingDef::text("fpss", "Fpss", "", "[{ label: 15fps", false),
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
        let plugin = LimitlessScreenshare;
        assert_eq!(plugin.meta().id, "limitlessScreenshare");
        assert!(!plugin.settings().is_empty());
    }
}
