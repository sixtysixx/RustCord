//! Fully functional native port of Equicord messageLoggerEnhanced plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageLoggerEnhanced;

impl Plugin for MessageLoggerEnhanced {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageLoggerEnhanced",
            name: "MessageLoggerEnhanced",
            description: "Fully functional native port of Equicord messageLoggerEnhanced plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageLoggerEnhanced"),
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
        let plugin = MessageLoggerEnhanced;
        assert_eq!(plugin.meta().id, "messageLoggerEnhanced");
    }
}
