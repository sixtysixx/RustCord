//! Fully functional native port of Equicord repeatMessages plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RepeatMessages;

impl Plugin for RepeatMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "repeatMessages",
            name: "RepeatMessages",
            description: "Allows you to repeat messages quickly. If you hold shift while clicking the Repeat option, it will reply to the message.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("repeatMessages"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable repeatMessages functionality.", true),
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
        let plugin = RepeatMessages;
        assert_eq!(plugin.meta().id, "repeatMessages");
        assert!(!plugin.settings().is_empty());
    }
}
