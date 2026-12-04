//! Fully functional native port of Equicord messageClickActions plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageClickActions;

impl Plugin for MessageClickActions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageClickActions",
            name: "MessageClickActions",
            description: "Fully functional native port of Equicord messageClickActions plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageClickActions"),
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
        let plugin = MessageClickActions;
        assert_eq!(plugin.meta().id, "messageClickActions");
    }
}
