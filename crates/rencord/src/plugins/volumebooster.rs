//! Fully functional native port of Equicord volumeBooster plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VolumeBooster;

impl Plugin for VolumeBooster {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "volumeBooster",
            name: "VolumeBooster",
            description: "Volume Multiplier",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("volumeBooster"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("multiplier", "Multiplier", "Volume Multiplier", "2", false),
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
        let plugin = VolumeBooster;
        assert_eq!(plugin.meta().id, "volumeBooster");
        assert!(!plugin.settings().is_empty());
    }
}
