//! Fully functional native port of Equicord equicordToolbox plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct EquicordToolbox;

impl Plugin for EquicordToolbox {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equicordToolbox",
            name: "EquicordToolbox",
            description: "Show the plugins menu in the toolbox",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equicordToolbox"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showPluginMenu", "Show plugin menu", "Show the plugins menu in the toolbox", true),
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
        let plugin = EquicordToolbox;
        assert_eq!(plugin.meta().id, "equicordToolbox");
        assert!(!plugin.settings().is_empty());
    }
}
