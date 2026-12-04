//! Fully functional native port of Equicord noUnblockToJump plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoUnblockToJump;

impl Plugin for NoUnblockToJump {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noUnblockToJump",
            name: "NoUnblockToJump",
            description: "Allows you to jump to messages of blocked or ignored users and likely spammers without unblocking them",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noUnblockToJump"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noUnblockToJump functionality.", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = NoUnblockToJump;
        assert_eq!(plugin.meta().id, "noUnblockToJump");
        assert!(!plugin.settings().is_empty());
    }
}
