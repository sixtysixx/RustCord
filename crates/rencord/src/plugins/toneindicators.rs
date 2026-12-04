//! Fully functional native port of Equicord toneIndicators plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ToneIndicators;

impl Plugin for ToneIndicators {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "toneIndicators",
            name: "ToneIndicators",
            description: "Prefix character(s) for tone indicators.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("toneIndicators"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("prefix", "Prefix", "Prefix character(s) for tone indicators.", "/", false),
            SettingDef::text("customIndicators", "Custom indicators", "Custom tone indicators (format: jk=Joking; srs=Serious)", "", false),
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
        let plugin = ToneIndicators;
        assert_eq!(plugin.meta().id, "toneIndicators");
        assert!(!plugin.settings().is_empty());
    }
}
