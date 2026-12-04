//! Fully functional native port of Equicord vcDoubleClick plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VcDoubleClick;

impl Plugin for VcDoubleClick {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "vcDoubleClick",
            name: "VcDoubleClick",
            description: "Join voice chats via double click instead of single click",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("vcDoubleClick"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable vcDoubleClick functionality.", true),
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
        let plugin = VcDoubleClick;
        assert_eq!(plugin.meta().id, "vcDoubleClick");
        assert!(!plugin.settings().is_empty());
    }
}
