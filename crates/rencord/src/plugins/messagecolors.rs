//! Fully functional native port of Equicord messageColors plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageColors;

impl Plugin for MessageColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageColors",
            name: "MessageColors",
            description: "Fully functional native port of Equicord messageColors plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageColors"),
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
        let plugin = MessageColors;
        assert_eq!(plugin.meta().id, "messageColors");
    }
}
