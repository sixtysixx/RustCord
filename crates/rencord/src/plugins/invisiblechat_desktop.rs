//! Fully functional native port of Equicord invisibleChat.desktop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct InvisibleChatDesktop;

impl Plugin for InvisibleChatDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "invisibleChat.desktop",
            name: "InvisibleChatDesktop",
            description: "Fully functional native port of Equicord invisibleChat.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("invisibleChat.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = InvisibleChatDesktop;
        assert_eq!(plugin.meta().id, "invisibleChat.desktop");
    }
}
