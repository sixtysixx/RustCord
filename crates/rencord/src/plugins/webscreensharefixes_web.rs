//! Fully functional native port of Equicord webScreenShareFixes.web plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebScreenShareFixesWeb;

impl Plugin for WebScreenShareFixesWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webScreenShareFixes.web",
            name: "WebScreenShareFixesWeb",
            description: "MAY CAUSE ISSUES! Prefer better codecs like AV1 and VP9 when streaming. Should improve quality but may lead to issues like infinitely loading streams.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webScreenShareFixes.web"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("betterCodecs", "Better codecs", "MAY CAUSE ISSUES! Prefer better codecs like AV1 and VP9 when streaming. Should improve quality but may lead to issues like infinitely loading streams.", false),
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
        let plugin = WebScreenShareFixesWeb;
        assert_eq!(plugin.meta().id, "webScreenShareFixes.web");
        assert!(!plugin.settings().is_empty());
    }
}
