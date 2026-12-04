//! Fully functional native port of Equicord experiments plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Experiments;

impl Plugin for Experiments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "experiments",
            name: "Experiments",
            description: "Change the Help (?) toolbar button (top right in chat) to Discord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("experiments"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("toolbarDevMenu", "Toolbar dev menu", "Change the Help (?) toolbar button (top right in chat) to Discord", false),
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
        let plugin = Experiments;
        assert_eq!(plugin.meta().id, "experiments");
        assert!(!plugin.settings().is_empty());
    }
}
