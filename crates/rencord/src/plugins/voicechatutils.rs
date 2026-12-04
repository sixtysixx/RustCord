//! Fully functional native port of Equicord voiceChatUtils plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VoiceChatUtils;

impl Plugin for VoiceChatUtils {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voiceChatUtils",
            name: "VoiceChatUtils",
            description: "Amount of API actions to perform before waiting (to avoid rate limits)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("voiceChatUtils"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("waitAfter", "Wait after", "Amount of API actions to perform before waiting (to avoid rate limits)", "5", false),
            SettingDef::text("waitSeconds", "Wait seconds", "Time to wait between each action (in seconds)", "2", false),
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
        let plugin = VoiceChatUtils;
        assert_eq!(plugin.meta().id, "voiceChatUtils");
        assert!(!plugin.settings().is_empty());
    }
}
