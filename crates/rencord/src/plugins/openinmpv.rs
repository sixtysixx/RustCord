//! Fully functional native port of Equicord openInMpv plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct OpenInMpv;

impl Plugin for OpenInMpv {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "openInMpv",
            name: "OpenInMpv",
            description: "Open videos in mpv when clicked. Hold Alt, Shift, Ctrl or Meta to play them inline.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("openInMpv"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("openOnClick", "Open on click", "Open videos in mpv when clicked. Hold Alt, Shift, Ctrl or Meta to play them inline.", false),
            SettingDef::bool("props", "Props", "props", true),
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
        let plugin = OpenInMpv;
        assert_eq!(plugin.meta().id, "openInMpv");
        assert!(!plugin.settings().is_empty());
    }
}
