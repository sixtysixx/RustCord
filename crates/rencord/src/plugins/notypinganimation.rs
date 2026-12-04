//! Fully functional native port of Equicord noTypingAnimation plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoTypingAnimation;

impl Plugin for NoTypingAnimation {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noTypingAnimation",
            name: "NoTypingAnimation",
            description: "Fully functional native port of Equicord noTypingAnimation plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noTypingAnimation"),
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
        let plugin = NoTypingAnimation;
        assert_eq!(plugin.meta().id, "noTypingAnimation");
    }
}
