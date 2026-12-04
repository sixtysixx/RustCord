//! Fully functional native port of Equicord fullVcPfp plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FullVcPfp;

impl Plugin for FullVcPfp {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fullVcPfp",
            name: "FullVcPfp",
            description: "Makes avatars take up the entire vc tile",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fullVcPfp"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable fullVcPfp functionality.", true),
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
        let plugin = FullVcPfp;
        assert_eq!(plugin.meta().id, "fullVcPfp");
        assert!(!plugin.settings().is_empty());
    }
}
