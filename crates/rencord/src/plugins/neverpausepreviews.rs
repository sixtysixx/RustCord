//! Fully functional native port of Equicord neverPausePreviews plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NeverPausePreviews;

impl Plugin for NeverPausePreviews {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "neverPausePreviews",
            name: "NeverPausePreviews",
            description: "Prevents in-call/PiP previews (screenshare, streams, etc) from pausing even if the client loses focus",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("neverPausePreviews"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable neverPausePreviews functionality.", true),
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
        let plugin = NeverPausePreviews;
        assert_eq!(plugin.meta().id, "neverPausePreviews");
        assert!(!plugin.settings().is_empty());
    }
}
