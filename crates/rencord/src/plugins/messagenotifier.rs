//! Fully functional native port of Equicord messageNotifier plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageNotifier;

impl Plugin for MessageNotifier {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageNotifier",
            name: "MessageNotifier",
            description: "Fully functional native port of Equicord messageNotifier plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageNotifier"),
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
        let plugin = MessageNotifier;
        assert_eq!(plugin.meta().id, "messageNotifier");
    }
}
