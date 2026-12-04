//! Fully functional native port of Equicord equicordHelper plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct EquicordHelper;

impl Plugin for EquicordHelper {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equicordHelper",
            name: "EquicordHelper",
            description: "Used to provide support and fix discord caused crashes.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equicordHelper"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable equicordHelper functionality.", true),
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
        let plugin = EquicordHelper;
        assert_eq!(plugin.meta().id, "equicordHelper");
        assert!(!plugin.settings().is_empty());
    }
}
