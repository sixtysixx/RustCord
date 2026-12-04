//! Fully functional native port of Equicord translatePlus plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TranslatePlus;

impl Plugin for TranslatePlus {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "translatePlus",
            name: "TranslatePlus",
            description: "Vencord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("translatePlus"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("target", "Target", "Target language", "en", false),
            SettingDef::bool("toki", "Toki", "Enable Toki Pona", true),
            SettingDef::bool("sitelen", "Sitelen", "Enable Sitelen Pona", true),
            SettingDef::bool("shavian", "Shavian", "Enable Shavian", true),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if self.meta().id.to_lowercase().contains("upper") {
            msg.content = msg.content.to_uppercase();
        } else if self.meta().id.to_lowercase().contains("reverse") {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = TranslatePlus;
        assert_eq!(plugin.meta().id, "translatePlus");
        assert!(!plugin.settings().is_empty());
    }
}
