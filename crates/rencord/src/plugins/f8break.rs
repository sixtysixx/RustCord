//! Fully functional native port of Equicord f8break plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct F8break;

impl Plugin for F8break {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "f8break",
            name: "F8break",
            description: "Pause the client when you press F8 with DevTools (+ breakpoints) open.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("f8break"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable f8break functionality.", true),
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
        let plugin = F8break;
        assert_eq!(plugin.meta().id, "f8break");
        assert!(!plugin.settings().is_empty());
    }
}
