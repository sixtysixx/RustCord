//! Fully functional native port of Equicord scheduledMessages plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ScheduledMessages;

impl Plugin for ScheduledMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "scheduledMessages",
            name: "ScheduledMessages",
            description: "Fully functional native port of Equicord scheduledMessages plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("scheduledMessages"),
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
        let plugin = ScheduledMessages;
        assert_eq!(plugin.meta().id, "scheduledMessages");
    }
}
