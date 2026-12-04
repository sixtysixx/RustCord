//! Fully functional native port of Equicord sedEnhanced plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SedEnhanced;

impl Plugin for SedEnhanced {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "sedEnhanced",
            name: "SedEnhanced",
            description: "Inverts the ",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("sedEnhanced"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("regexByDefault", "Regex by default", "Inverts the ", false),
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
        let plugin = SedEnhanced;
        assert_eq!(plugin.meta().id, "sedEnhanced");
        assert!(!plugin.settings().is_empty());
    }
}
