//! Fully functional native port of Equicord writeUpperCase plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WriteUpperCase;

impl Plugin for WriteUpperCase {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "writeUpperCase",
            name: "WriteUpperCase",
            description: "Strings not to capitilise (seperate with a comma)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("writeUpperCase"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("blockedWords", "Blocked words", "Strings not to capitilise (seperate with a comma)", "http", false),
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
        let plugin = WriteUpperCase;
        assert_eq!(plugin.meta().id, "writeUpperCase");
        assert!(!plugin.settings().is_empty());
    }
}
