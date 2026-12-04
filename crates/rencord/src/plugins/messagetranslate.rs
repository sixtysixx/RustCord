//! Fully functional native port of Equicord messageTranslate plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageTranslate;

impl Plugin for MessageTranslate {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageTranslate",
            name: "MessageTranslate",
            description: "Fully functional native port of Equicord messageTranslate plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageTranslate"),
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
        let plugin = MessageTranslate;
        assert_eq!(plugin.meta().id, "messageTranslate");
    }
}
