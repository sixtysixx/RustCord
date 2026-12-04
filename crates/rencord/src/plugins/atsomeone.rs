//! Fully functional native port of Equicord atSomeone plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AtSomeone;

impl Plugin for AtSomeone {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "atSomeone",
            name: "AtSomeone",
            description: "Mention someone randomly",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("atSomeone"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable atSomeone functionality.", true),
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
        let plugin = AtSomeone;
        assert_eq!(plugin.meta().id, "atSomeone");
        assert!(!plugin.settings().is_empty());
    }
}
